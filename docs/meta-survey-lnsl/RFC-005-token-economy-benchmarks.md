# RFC-005: Token Economy Benchmarks and Evaluation

**Status:** Proposed methodology\
**Depends on:** RFC-001 through RFC-004

## 1. Purpose

Establish a reproducible methodology to determine whether LNSL reduces
the actual token cost of successfully completing programming tasks.

The primary metric is not source length. It is total model-token
expenditure per verified task.

## 2. Primary objective

For a task corpus, minimize expected task token cost:

`E[C_task] = E[C_generation + C_context + C_repair + C_verification]`

All terms are measured using actual tokenizer counts for the evaluated
model.

The objective is subject to: - Equivalent task behavior. - Equivalent or
explicitly compared safety guarantees. - Correctness tests passing. -
Acceptable runtime performance. - Acceptable compilation and build
time. - Maintainable resulting programs.

## 3. Metrics

  -----------------------------------------------------------------------
  Metric                              Definition
  ----------------------------------- -----------------------------------
  Source token count                  Tokens in final authored source

  Generation tokens                   Tokens emitted during initial
                                      generation

  Context tokens                      Tokens supplied to the model during
                                      the task

  Repair tokens                       Tokens emitted after failed
                                      attempts

  Verification tokens                 Tokens spent obtaining and
                                      interpreting test/compiler feedback

  Total task tokens                   Sum of the above

  First-pass success                  Task passes without repair

  Final success                       Task passes after permitted repair
                                      budget

  Compilation time                    Cold and incremental

  Runtime performance                 Workload benchmark

  Binary size                         Produced artifact size

  Evaluator cost                      Compile-time execution work

  Expansion size                      Generated declarations/IR size
  -----------------------------------------------------------------------

Token counts must distinguish input and output tokens. Tool traffic and
non-model computation should be recorded separately.

## 4. Benchmark corpus

Initial required workloads:

  ID    Workload                     Primary language capability
  ----- ---------------------------- ---------------------------------
  B01   CRUD service                 Derivation and structural types
  B02   Data pipeline                Projection and composition
  B03   Concurrent worker pool       Ownership and concurrency
  B04   Binary protocol parser       Low-level systems programming
  B05   Generic collection library   Parametric programming
  B06   Serialization framework      Reflection and derivation
  B07   SIMD matrix operation        Specialization
  B08   Database abstraction         Effects and transformations
  B09   Compiler transformation      Metaprogramming
  B10   Incremental feature change   Delta editing and LCI

Each task must have: - A fixed task specification. - A reference
implementation. - Behavioral tests. - Relevant performance tests. -
Defined completion criteria. - A fixed repair policy.

## 5. Experimental controls

Comparisons MUST control: - Model identifier and version. - Tokenizer
version. - Prompt/task specification. - Available documentation. - Tool
access. - Sampling parameters where configurable. - Repair budget. -
Test suite. - Hardware and compiler configuration for runtime
measurements.

Equivalent tasks must be used across languages. Language-specific idioms
are allowed, but the behavioral contract must remain the same.

## 6. Model diversity

Evaluate more than one model family. Do not optimize the grammar
exclusively for one proprietary tokenizer.

Record exact model and tokenizer versions. If a tokenizer is
unavailable, exclude exact token claims for that model rather than
substituting character counts.

## 7. Ablation studies

Measure the marginal contribution of: - Structural projections. -
Contextual placeholders. - Pipelines. - Type inference. - Derivation. -
Unified metaprogramming. - Semantic deltas. - LCI summaries. -
Incremental diagnostics.

For each feature, compare the full system against a controlled version
with that feature disabled.

## 8. Reporting

Reports SHOULD include: - Median and distribution of total task
tokens. - Input/output token split. - First-pass and final success
rates. - Repair attempts. - Runtime and binary-size comparisons. -
Compile-time and incremental build costs. - Per-workload results. -
Model-specific results.

Do not report only the best workload or only source compression ratio.

## 9. Success criteria

The project should set quantitative targets only after the first
baseline corpus is run. Premature percentage targets risk encouraging
syntax tricks that harm correctness.

A feature should be accepted when it demonstrates a measurable net
benefit or a necessary semantic/safety capability without unacceptable
regressions.

## 10. Threats to validity

Potential confounders: - Model familiarity with Rust versus a new
language. - Unequal library maturity. - Prompt engineering
differences. - Different abstraction quality. - Tokenizer-specific
lexical effects. - Compilation feedback quality. - Benchmark
overfitting. - Different levels of runtime optimization.

The report must identify these limitations.

## 11. Reproducibility

Store: - Task corpus version. - Source outputs. - Prompt transcripts,
subject to privacy controls. - Compiler version. - Model and tokenizer
identifiers. - Build configuration. - Test outputs. - Measurement
scripts.

Benchmark results must be regenerable from versioned inputs.
