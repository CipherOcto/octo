# Meta-programming design survey: LNSL (ChatGPT)

Source: `https://chatgpt.com/c/6b2ff6bb-1cf0-83b0-86b1-1fafc7c71165`
Retrieved: 2026-12-26, via the logged-in `site-login`/cloakbrowser ChatGPT
profile.
Generated package downloaded: `lnsl-rfc-0.1.zip` (20,222 bytes, 6 RFCs +
README, extracted under [meta-survey-lnsl/](meta-survey-lnsl/)).
Status: external survey input for later review; not a Snake decision. No code
or proposal here is adopted. Compare against D106, Tern, and ax before
deciding anything.

## Conversation summary

The conversation starts from “LLM-generated source code with token cost as
main goal” and revises the objective to **minimum total LLM token expenditure
per successfully completed programming task**:

```text
C_total = C_generation + C_context + C_correction
```

(C_expansion is also discussed as the cost of expressing generated
implementations.) The key principle is: *do not require an LLM to generate
information the compiler can deterministically recover.* It emphasizes real
tokenizer measurements over character counts, generation reliability as a
first-class metric, and the distinction between source compression and
knowledge compression.

Proposed language direction before the RFC package:

- **Structural compression:** first-class `.field` projections, nested paths,
  structural patterns such as `{active:true,age:>=18}`, pipelines (`|>`),
  contextual placeholders (`_`), operator-as-partial-application, and
  multi-declaration derivation.
- **Delta-native editing:** models emit compact structural modifications
  (`modify User {email:str}`) against stable declaration identities rather than
  regenerating whole files; validated transactionally with incremental
  invalidation and rollback. Claimed potentially more valuable than a 20%
  ordinary syntax reduction.
- **LLM-oriented metaprogramming:** `derive`/profiles and compile-time
  functions over type metadata, with expansions inspectable on demand; avoid
  magical `all` behavior and keep reusable project conventions as compile-time
  values.
- **LLM Context Interface (LCI):** compiler-provided module/type/API summaries,
  dependency graphs, available transformations, concise structured diagnostics
  and changed declarations, instead of making the model reread whole modules.
- **Tokenizer-aware syntax:** test candidate forms against multiple actual
  model tokenizers; avoid punctuation storms and rare Unicode; keep the
  language usable across model families.
- **Evaluation first:** benchmark CRUD APIs, data pipelines, worker pools,
  binary parsers, generic collections, serialization, SIMD, database and
  compiler tasks against Rust/Zig/C++/Python on generation/context/correction
  tokens, first-pass compile success, repair tokens, runtime, binary size and
  compile time.

The user selected: **aggressive source compression**, **both source and
structural-delta editing**, and **adaptive type annotations**. The assistant
then produced the LNSL RFC 0.1 package.

## Generated RFC package

See [meta-survey-lnsl/](meta-survey-lnsl/):

- `README.md` — design decisions, core thesis, implementation guardrail.
- `RFC-001-language-kernel.md` — lexical model, bindings, grammar sketch,
  expression semantics, structural projections, contextual placeholders,
  pipelines, composition, structural patterns, adaptive type annotations,
  capabilities, ADTs, effects/ownership hooks, canonical formatting and
  kernel acceptance tests. Explicitly marks open questions such as operator
  precedence, placeholder arity, generic syntax and parsing ambiguities.
- `RFC-002-metaprogramming.md` — one compile-time model with logical stages
  CT/GEN/RT, compile-time declarations (`@comptime`), evaluator model, typed
  syntax objects/quotation, hygiene, reflection over `fields`/`methods`/
  `variants`/`layout`/`type_of`/`has_field`, derivation, specialization
  (cache identity, budgets, termination, coherence), typed rewrite rules,
  transformation algebra, compile-time capabilities/security, caching,
  expansion inspection and acceptance tests.
- `RFC-003-semantic-graph-and-deltas.md` — Canonical Semantic Graph (CSG),
  stable semantic identities independent of names/lines/offsets, equal
  source and delta interfaces, delta ops (`add`/`modify`/`remove`/`rename`/
  `derive`/`move`/`replace`/`assert`), delta addressing, transactional
  semantics and conflicts, source synchronization, generated declarations,
  incremental invalidation, equivalence, undo/audit and acceptance tests.
- `RFC-004-llm-context-interface.md` — LCI goals/forms/query operations,
  summary levels, token budgets, tokenizer adapters, symbol/type/
  transformation discovery, structured diagnostics, freshness/versioning,
  security and acceptance tests.
- `RFC-005-token-economy-benchmarks.md` — total token metric, corpus,
  experimental controls, model diversity, ablations, reporting, success
  criteria, threats to validity and reproducibility.
- `RFC-006-rust-bootstrap-architecture.md` — Rust bootstrap + LLVM layout,
  components, parser, semantic graph, types, compile-time evaluator, SIR/CSG/
  MIR/BIR/LLVM IR, incremental compilation, LCI implementation, build/test
  strategy, implementation sequence, self-hosting and prototype acceptance
  criteria.

The conversation ends by recommending the next milestone start with a grammar
and tokenizer experiment rather than the LLVM backend, because foundational
syntax mistakes would propagate.

## Review against Snake D106

- Compare LNSL’s aggressive compression and delta-native editing against
  Snake’s existing canonical formatter, structured MIR, and acceptance that
  rows/cases do not include every proposed feature.
- Compare the unified CT/GEN/RT evaluator, typed syntax objects, reflection,
  derivation, specialization, and rewrite algebra against Tern’s four levels
  and ax’s staging-as-meta model.
- Note the shared prerequisite across all three surveys: measure real
  tokenizer/task cost before committing a large language surface; LNSL also
  makes compiler-assisted context (LCI) a first-class subsystem, which Snake
  currently approximates with `snake-dev` and snapshots/diagnostics rather
  than a model-facing query interface.
- Potential fit with Snake’s D106 guardrails: keep any future generic/
  compile-time design centralized, staged, deterministic, inspectable, and
  explicitly budgeted; do not adopt aggressive surface compression or delta
  editing without a recorded decision and corpus evidence.
