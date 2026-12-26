# RFC-001: Language Kernel, Syntax and Core Semantics

**Status:** Proposed baseline\
**Depends on:** None\
**Target implementation:** Rust bootstrap compiler

## 1. Purpose

Define the smallest coherent language kernel that supports compact
LLM-authored source, deterministic parsing, static semantics and LLVM
lowering.

The language MUST optimize for semantic density and generation
reliability rather than minimum character count. Aggressive compression
MUST NOT rely on uncontrolled context-sensitive guessing.

## 2. Design goals

1.  Minimize tokens needed to express common programming intent.
2.  Eliminate declarations and annotations that can be recovered
    deterministically.
3.  Make structural projections, pipelines, partial application and
    pattern matching native.
4.  Preserve explicit forms for ambiguous, unsafe or contract-sensitive
    operations.
5.  Ensure different surface forms can normalize to the same semantic
    representation.
6.  Support both human inspection and reliable machine generation.

## 3. Non-goals for the kernel

The initial kernel does not attempt to specify: - A complete ownership
and lifetime system. - A complete effect system. - Arbitrary dependent
types. - A universal optimizer rewrite language. - Runtime reflection by
default. - A final standard library. - A final ABI for every target.

These are specified in later RFCs or follow-up documents.

## 4. Lexical model

The language SHOULD use ASCII syntax for core operators and keywords.
Unicode identifiers MAY be supported, but Unicode operators are excluded
from the initial design.

Provisional tokens:

  Purpose                                 Form
  --------------------------------------- ---------------
  Function declaration                    `fn`
  Type declaration                        `type`
  Constant declaration                    `const`
  Mutable binding                         `:=`
  Mutation                                `~=`
  Type annotation                         `:`
  Result type                             `->`
  Pipeline                                `|>`
  Composition                             `>>`
  Contextual placeholder                  `_`
  Compile-time marker                     `@comptime`
  Derivation marker                       `@derive`
  Specialization marker                   `@specialize`
  Generic/compile-time parameter marker   `#`

The lexical inventory is provisional until tokenizer benchmarks are run
against representative model tokenizers. Character count is not an
acceptable proxy for token cost.

### 4.1 Bindings

Provisional semantics:

``` text
x = 10       // immutable binding
y := 20      // mutable binding
y ~= 30      // mutation
```

-   `=` introduces an immutable binding.
-   `:=` introduces a mutable binding.
-   `~=` mutates an existing mutable place.
-   Mutation is subject to ownership and borrowing rules.
-   Rebinding an immutable name is an error.

**OPEN:** Whether `const` is a distinct compile-time binding class or a
modifier on immutable bindings. Initial recommendation: `const` means
compile-time evaluable immutable value; ordinary `=` means immutable
runtime-capable binding.

## 5. Core grammar sketch

This grammar is intentionally incomplete. It establishes the shape of
the language, not every precedence or ambiguity rule.

``` ebnf
program         = { declaration } ;

declaration     = binding
                | function
                | type_decl
                | import_decl
                | transform_decl ;

binding         = ["const"] identifier "=" expression
                | identifier ":=" expression ;

function        = "fn" identifier [generic_params]
                  "(" [parameters] ")"
                  ["->" type]
                  [constraints]
                  "=" expression ;

type_decl       = ["type"] identifier [generic_params]
                  "=" type_expression ;

expression      = literal
                | identifier
                | projection
                | call
                | lambda
                | pipeline
                | binary_expression
                | conditional
                | match_expression
                | block ;

pipeline        = expression "|>" expression ;

projection      = "." identifier ;

lambda          = [parameters] "=>" expression ;
```

A complete grammar MUST define: - Operator precedence and
associativity. - Newline and semicolon behavior. - Generic application
versus comparison parsing. - Record literals versus block expressions. -
Lambda parameter inference. - Placeholder binding rules. - Pattern
grammar. - Error recovery boundaries.

## 6. Expression-oriented semantics

Functions, conditionals, match expressions and blocks produce values.

``` text
fn max(a,b) = if a>b then a else b

fn classify(x) = {
    if x<0 then "negative"
    else if x>0 then "positive"
    else "zero"
}
```

`return` MAY be supported for early function exit. It is not required
for ordinary expression results.

The compiler MUST preserve evaluation order and observable side effects
during normalization and lowering.

## 7. Structural projections

A projection such as `.name` is a first-class expression. In a
function-taking context, it denotes a callable field projection.

``` text
users |> map(.name)
users |> filter(.active)
orders |> map(.customer.address.city)
```

The compiler resolves the projection against the inferred input type. It
MUST report an error if the field does not exist or if the projection is
ambiguous.

Projection semantics do not imply copying. Borrow, copy or move behavior
is determined by the ownership rules and the receiving operation.

Equivalent explicit form:

``` text
users |> map(u => u.name)
```

Both forms SHOULD normalize to equivalent semantic operations when their
ownership and evaluation behavior match.

## 8. Contextual placeholders and partial application

`_` denotes an argument supplied by the surrounding call or pipeline
context.

``` text
values |> map(_*2)
values |> filter(_>10)
values |> fold(_+_,0)
```

The compiler MUST determine placeholder arity from a deterministic rule.
If more than one interpretation is valid, it MUST report ambiguity
rather than guess.

Explicit lambdas remain available:

``` text
pairs |> map((x,y) => x+y)
```

**OPEN:** Final placeholder grammar, including whether multiple `_`
occurrences refer to distinct positional arguments or whether a separate
syntax is required.

## 9. Pipeline semantics

The pipeline operator passes its left operand to the designated input
position of the right expression.

``` text
x |> f
```

is equivalent to `f(x)`.

``` text
x |> f(a,b)
```

is equivalent to `f(x,a,b)` only when the function's designated pipeline
input is its first unfilled parameter. Functions MAY declare a different
pipeline input position in a later extension.

Pipelines associate left-to-right:

``` text
x |> f |> g |> h
```

is equivalent to `h(g(f(x)))`.

Evaluation order and side effects MUST be preserved.

## 10. Composition

`f >> g` denotes a function that applies `f`, then `g`.

``` text
clean = trim >> lowercase
```

Composition is type-checked. Fusion is an optimization and MUST preserve
semantics.

## 11. Structural patterns

Patterns support: - Record-field constraints. - Literal matching. - Type
tests. - Range constraints. - Optional and result variants. - Nested
patterns. - Guards.

Examples:

``` text
if user is {active:true,age:>=18}:
    grant(user)

eligible = users |> filter({active:true,age:>=18})
```

Pattern matching MUST define behavior for absent fields, extra fields,
variant exhaustiveness and ownership of extracted values.

## 12. Types and adaptive annotations

The language uses static typing with inference.

Inference is preferred where constraints uniquely determine types.
Annotations SHOULD be used at public API boundaries and MUST be required
when inference cannot produce one unambiguous type.

``` text
fn double(x) = x*2
fn double(x:f64) -> f64 = x*2
```

The compiler MUST NOT silently invent a type to resolve ambiguity.

### 12.1 Structural and nominal types

Structural record example:

``` text
User = {id:UUID,name:str,active:bool}
```

Nominal wrappers:

``` text
type UserId = UUID
type SessionId = UUID
```

Nominal types remain distinct even when their representations match.
Conversions between them require explicit rules.

### 12.2 Parametric types

``` text
fn add[T](a:T,b:T) = a+b
```

Type parameters are inferred where possible. Explicit application MAY be
used:

``` text
add[i32](1,2)
```

Compile-time value parameters use a provisional `#` marker:

``` text
fn make[#N:usize,T](...) -> Vector[T,N] = ...
```

The exact grammar and distinction between type parameters and value
parameters remain open.

### 12.3 Capabilities

Generic constraints express required operations:

``` text
fn sort(xs) where Element(xs):Ordered = ...
```

A capability may be satisfied by an explicit implementation or permitted
structural conformance. The language MUST define coherence and overlap
rules before structural implementations become widely usable.

### 12.4 Algebraic data types

``` text
Result[T,E] = Ok(T) | Err(E)
Option[T] = Some(T) | None
```

Match expressions SHOULD be exhaustive by default.

## 13. Error and optional propagation

Provisional operators:

``` text
value = operation()?
name = user?.account?.name
```

`?` propagates a compatible error or absence result. The exact
conversion and residual rules MUST be specified. Optional chaining MUST
preserve short-circuit behavior.

## 14. Effects and ownership hooks

The kernel reserves syntax for effects and ownership annotations but
does not fully specify them.

``` text
fn read(path:str) -> Bytes !{IO}
fn process(data:&Data) = ...
fn update(data:&mut Data) = ...
```

See RFC-002 for compile-time effects and RFC-006 for bootstrap
implementation sequencing. A separate ownership/effects semantics
document is required before systems-language stability.

## 15. Canonical formatting

Multiple source forms MAY be accepted, but the toolchain SHOULD provide
one canonical formatter. Formatting MUST preserve comments, source
annotations and semantic distinctions.

## 16. Kernel acceptance tests

-   Inferred function types.
-   Structural record declaration.
-   Field projection.
-   Pipeline composition.
-   Placeholder inference and ambiguity rejection.
-   Exhaustive pattern matching.
-   Error propagation.
-   Equivalent surface forms normalize consistently.
-   Invalid field projection produces a localized diagnostic.
-   Canonical formatting round-trips without semantic change.
