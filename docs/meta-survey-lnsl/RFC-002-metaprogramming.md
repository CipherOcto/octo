# RFC-002: Unified Staged Metaprogramming

**Status:** Proposed architecture\
**Depends on:** RFC-001\
**Implementation priority:** Early; evaluator architecture must precede
broad language expansion.

## 1. Purpose

Specify one compile-time computational model for: - Compile-time
functions and constants. - Syntax transformation. - Reflection. - Type
construction. - Declaration derivation. - Generic specialization. -
Typed IR rewrites.

The language MUST NOT require separate macro, template, constexpr,
reflection and code-generation languages.

## 2. Design principle

Metaprogramming is ordinary language computation executed at a specified
compilation stage over typed values, types, syntax objects or semantic
IR.

A transformation is not fundamentally textual substitution.

## 3. Stages

The model defines three conceptual stages:

  -----------------------------------------------------------------------
  Stage                   Name                    Meaning
  ----------------------- ----------------------- -----------------------
  CT                      Compile time            Evaluate compile-time
                                                  functions and inspect
                                                  compile-time values

  GEN                     Generation              Construct syntax,
                                                  types, declarations and
                                                  specialized
                                                  implementations

  RT                      Runtime                 Execute the resulting
                                                  program
  -----------------------------------------------------------------------

These are logical stages, not separate languages or necessarily separate
compiler processes.

A stage transition MUST be explicit or inferable from a declaration
whose semantics are fixed by the language.

## 4. Compile-time declarations

Provisional syntax:

``` text
const N = 64

fn make_op[#N]() @comptime =
    fn(x:Vector[f32,N]) = x*2
```

A compile-time function can return: - A compile-time value. - A type. -
A syntax object. - A declaration set. - A specialized function. - A
typed semantic transformation.

The result MUST be validated before it becomes part of the runtime
program.

## 5. Evaluator model

The evaluator operates over a restricted, typed subset of the language.

Initial supported operations: - Literals and constants. - Arithmetic and
comparisons. - Branching and bounded iteration. - Function calls. - Type
construction. - Reflection queries. - Syntax-object construction. -
Declaration generation. - Approved compile-time capabilities.

The evaluator MUST have deterministic semantics for pure computations.

## 6. Syntax objects and quotation

Generated source MUST be represented as structured syntax objects, not
assembled as arbitrary strings.

Illustrative, non-final syntax:

``` text
fn make_getter(T,field) @comptime {
    assert has_field(T,field)
    return syntax {
        fn get(x:T) = x.field
    }
}
```

The final quotation and unquotation grammar is OPEN.

Syntax objects MUST retain: - Structural node kind. - Identifier
identity and hygiene context. - Source provenance. -
Generated-versus-authored origin. - Relevant type information when
available.

## 7. Hygiene and name capture

Generated identifiers are hygienic by default.

The language MUST provide explicit operations for: - Creating fresh
identifiers. - Referencing a caller binding. - Intentional capture. -
Exporting generated declarations. - Resolving names in a selected scope.

Accidental capture MUST NOT depend on textual insertion order.

## 8. Reflection

Compile-time reflection exposes type and declaration metadata.

Provisional operations:

``` text
fields(T)
methods(T)
variants(T)
layout(T)
type_of(x)
has_field(T,name)
```

Reflection results are compile-time values unless runtime reflection is
explicitly requested.

Reflection MUST respect visibility and module boundaries. Private
implementation details are not automatically exposed to unrelated
compile-time code.

## 9. Derivation

Derivation is a compile-time transformation from type metadata to
declarations.

``` text
@derive(Eq,Hash,Serialize,Debug)
User = {
    id:UUID,
    name:str,
    active:bool
}
```

Users can define derivations using the same evaluator and syntax-object
API.

A derivation MUST declare generated names and must produce inspectable
expansion provenance.

## 10. Specialization

Specialization selects or generates an implementation using
compile-time-known parameters.

``` text
@specialize
fn matrix_mul[#M,#N,#K](a,b) = ...
```

Specialization keys may include: - Type arguments. - Compile-time value
arguments. - Target architecture. - Layout constraints. - Explicit
specialization conditions.

The compiler MUST define: - Cache identity. - Duplicate-specialization
behavior. - Fallback implementation selection. - Resource budgets. -
Termination safeguards. - Interaction with generic coherence.

Specialization MUST NOT cause runtime behavior to depend on hidden
compiler state.

## 11. Typed rewrite rules

Illustrative syntax:

``` text
rewrite {
    map(f,map(g,x)) => map(f>>g,x)
}
```

Rules operate on typed semantic IR, not raw text.

A rewrite is valid only when it preserves observable semantics under the
applicable type, effect, ownership and floating-point rules.

Rewrite classes:

1.  **Required normalization:** semantics-preserving canonicalization.
2.  **Optional optimization:** semantics-preserving performance rewrite.
3.  **Domain rewrite:** user-defined transformation within a declared
    semantic domain.

The compiler MUST NOT assume algebraic identities that are invalid for
the active numeric or effect semantics. For example, floating-point
reassociation is not generally valid under strict IEEE behavior.

## 12. Transformation algebra

Transformations are first-class values and can be composed.

Provisional operators:

  Operator   Proposed meaning
  ---------- ----------------------------------------
  `>>`       Sequential composition
  `&`        Compatible parallel composition
  `+`        Aggregate generated declarations
  `*`        Apply/repeat over a collection
  `?`        Conditional transformation
  `|>`       Pipeline a value into a transformation

These meanings remain provisional until type rules and ambiguity tests
are complete.

A transformation MUST declare its input and output domains, whether
inferred or annotated.

## 13. Compile-time capabilities and security

Compile-time execution is sandboxed by default.

Capabilities may include: - Reading declared files. - Writing declared
generated outputs. - Environment access. - Network access. - Tool
invocation.

External effects MUST be explicitly granted and included in dependency
tracking.

The evaluator MUST enforce: - Instruction or fuel budget. - Memory
budget. - Recursion/stack limit. - Deterministic default behavior. -
Dependency recording. - Reproducible cache keys. - Cancellation. - Clear
diagnostics on budget exhaustion.

## 14. Caching

A compile-time result cache key MUST account for: - Transformation
identity and version. - Input values and types. - Referenced
compile-time declarations. - Imported compile-time dependencies. -
Granted capabilities and their observed inputs. - Target configuration
when relevant.

A cache hit MUST be observationally equivalent to reevaluation under the
same declared inputs.

## 15. Expansion inspection

The compiler MUST expose generated output and provenance.

Provisional CLI:

``` text
lnsl expand path/to/file
lnsl expand module.symbol
```

Expansion output SHOULD include: - Generated declarations. - Originating
transformation. - Compile-time arguments. - Source locations. -
Specialization key. - Cache status.

## 16. Evaluator bootstrap strategy

Implement the evaluator as a Rust interpreter over the language's typed
compile-time subset. Do not implement the language's macro semantics
using Rust procedural macros.

The evaluator should eventually be self-hostable.

## 17. Acceptance tests

-   Compile-time arithmetic and branching.
-   Type reflection.
-   Syntax-object generation.
-   Hygiene and intentional capture.
-   User-defined derivation.
-   Generic specialization.
-   Rewrite correctness under effects.
-   Deterministic evaluation.
-   Budget exhaustion diagnostics.
-   Capability denial.
-   Reproducible cache behavior.
