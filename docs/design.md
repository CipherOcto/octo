# Design: Octo 🐙

> **Canonical role:** current language semantics, ABI, pipeline, and non-goals (no implementation-status history or measured totals).

This document is normative for the current prototype semantics. Decisions
that settle design questions are recorded in `docs/decisions.md`; current
state and pitfalls are in `docs/handover.md`; milestone history and forward
directions are in `docs/plan.md`.

## 1. Goal

Design a fresh Python-ish systems language that takes the best engineering
ideas from Blood, Rust, Rattle, and Ahsare, and build a smallish prototype with
a Rust bootstrap and an LLVM native backend.

The prototype should prove four things:

1. Python-like syntax can feel natural without dynamic semantics or Python
   compatibility baggage.
2. Ownership and memory safety can work without writing lifetime annotations
   in the surface language.
3. Contracts can be a normal compiler stage, with runtime enforcement first
   and honest proof-lite verdicts later.
4. A small compiler can have a fast, inspectable, deterministic development
   loop and emit native code through LLVM textual IR.

## 2. What is borrowed from where

| Source | Take | Do not take |
| --- | --- | --- |
| Blood | Single canonical pipeline; inspectable `--emit` stages; textual LLVM IR emitter; trace interpreter over checked IR; deterministic golden tests; source-located runtime errors; freestanding runtime; fast single-binary workflow | Its full BIR/query/store complexity, self-hosting bootstrap, or UI stack in the prototype |
| Rust | Move semantics and explicit `.clone()`; enums and `match`; `Option`/`Result`; Cargo workspace; `rustc` bootstrap host; LLVM as backend | Surface lifetime annotations, macros, traits-heavy generics, and heavyweight stdlib in the first prototype |
| Rattle | Contracts/verification as a first-class pipeline stage with honest `proved`/`unknown`/`failed` outcomes; respect for a trust boundary | AnTT, dependent types, a proof assistant, a verified backend, x86 model, Bazel, multi-hour bootstrap |
| Ahsare | Python spelling and indentation; `requires`/`ensures`; agent-readable diagnostics (what failed, where, one fix); honest reporting of negative measurements | Python compatibility, `.py`/`.ahs` dual semantics, multiple execution paths (tree-walk, VM+Cranelift, JIT, C99 AOT, WASM), AI/GPU features |

The prototype is deliberately narrower than any of the four.

## 3. Language slice

### 3.1 Surface syntax

Python-style indentation, `def`, `if`/`elif`/`else`, `while`, `for`, `struct`,
`enum`, `match`, and `#` comments. Example:

```python
struct Point:
    x: Int
    y: Int

enum Shape:
    Dot
    Line(Int, Int)

def clamp(x: Int, lo: Int, hi: Int) -> Int:
    requires lo <= hi
    ensures lo <= result and result <= hi
    if x < lo:
        return lo
    elif x > hi:
        return hi
    else:
        return x

def bump(x: mut ref Int):
    x = x + 1

def main():
    p = Point(clamp(7, 0, 5), 2)
    match p:
        case _:
            print(p.x + p.y)
```

- Working file extension: `.octo` (placeholder).
- Blank lines and comments are not significant to layout; indentation creates
  `INDENT`/`DEDENT` tokens. Mixed tabs and spaces in one block are rejected
  with a dedicated diagnostic.
- Function signatures require parameter annotations (`name: Type`); the return
  annotation is optional and defaults to `None`. `main` takes no parameters and
  returns `None`; calling `main` from a program is rejected (D007).
- Top-level declarations (`def`, `export "C" def`, `extern "C":`,
  `struct`, `enum`, `const`) may appear in any order. `export "C" def name(...):`
  defines a normal function plus a C-ABI export wrapper for Rust callers
  (D021). `struct Name:` has indented `[pub] field: Type` lines; a `pub`
  field is visible outside its declaring module, while an unmarked field is
  module-private (`E0003` on cross-module field access or positional
  construction; the declaring module and its methods retain access, and
  private-field structs can be returned/constructed through public functions
  or methods) (D133). `enum Name:` has indented
  variants `Name` or `Name(Type, ...)`; enum variants and their fields remain
  accessible through a public enum. Structs are constructed positionally;
  user enum variants are qualified (`Shape.Line(1, 2)`).
- Attributes `@name` and `@name(args)` may appear one per line before
  top-level declarations (`pub`/`export`/`def`/`struct`/`enum`/`trait`/
  `impl`/`const`/`test`), struct fields, enum variants, trait method
  signatures, and impl methods (D458, D520). Arguments are restricted to
  identifier, integer, string, or `Bool` tokens stored as canonical text;
  trailing commas and attachment to `module`/`import`/`extern` or other
  targets are rejected. The lexer, parser, formatter, and `octo-dev`
  outline/show render attributes, reflection includes trait and impl method
  attributes, and the resolver explicitly rejects every attribute with
  `E0001` until C2 attribute/derive expansion lands.
- Locals are inferred from first assignment (`x = expr`) or declared with an
  annotation (`x: Type = expr`). Annotations enable deferred construction
  such as `x: Option[Int] = None` and `xs: List[Int] = []`. Local bindings are
  mutable by default; assigning a visible outer variable reassigns it and
  types never change after declaration. Local shadowing is not allowed (loop
  variables and pattern bindings introduce fresh scopes).
- `if`/`elif`/`else`, `while`, `for i in start..end` (half-open, bounds
  evaluated once), `break`, `continue`, and `for x in xs` over `List[T]` are
  implemented. Value iteration requires a `Copy` element type; affine
  elements use a range plus `xs[i].clone()`. Comparisons are not chained
  (`a < b < c` does not mean a range test; use `and`).
- `match expr:` is statement-only, with `case Pattern:` arms. Patterns are
  `Some(x)`, `None`, `Ok(v)`, `Err(e)`, `Enum.Variant(bindings)`,
  `Enum.Unit`, and `_` discard bindings; all variants must be covered
  (`E0007`). Matching an affine scrutinee moves it: every variant field is
  transferred into the arm's bindings (including wildcard bindings), so the
  scrutinee local no longer owns those fields and must not drop them again
  when the hidden scrutinee temporary is reused (D322).
- Functions may begin with `requires`/`ensures` clauses before executable
  statements; `result` is available in `ensures` only for `Int` and `Bool`
  return types (D014). Loops may begin with `invariant` clauses before their
  body statements. `assert expr` is a statement. Top-level `test "name":`
  blocks declare tests (D014). `octo test` runs selected tests on the
  interpreter by default; `octo test --native` compiles each selected test as
  its own native executable with the selected backend and preserves the same
  selection, status/summary output, body-stdout suppression, trap reason, and
  exit codes (D397).
- A file may start with `module <name>` (`E0001` if late); otherwise its
  module name is the file stem. `import "relative/path.octo"` loads another
  file relative to the importing file; `import prelude` loads the
  compiler-embedded module `prelude` (`pub def min`, `max`, `abs`), whose
  source is `crates/compiler/src/prelude.octo` embedded with `include_str!`
  (D113).
  `pub` marks top-level `def`/`struct`/`enum`/`const` declarations (including
  methods) as visible to direct importers; imports are not transitive, imported names
  colliding with local/extern/imported names are `E0008`, and private names
  are absent (`E0003`). User type names stay program-global, methods must be
  declared in their owner type's module, public declarations cannot expose
  private user types, and `main`/tests are entry-module-only (D109). Resolution
  also derives a canonical in-memory module interface per source module before
  monomorphization (public structs/enums with field visibility/variants,
  public functions/methods/associated functions, public constants, exported
  ABI functions, extern declarations, sorted direct imports, and canonical
  re-export records for `pub import` edges) with a versioned deterministic
  fingerprint (`octo-module-interface-v3`/`octo-iface-v3:` since D133,
  now `octo-module-interface-v6`/`octo-iface-v6:` with public contract
  signatures since D215, public traits/impls/bounds since D391/D392, and
  generic trait-method and impl-target parameters since D392);
  interfaces include public `requires`/`ensures`
  clause texts for functions/methods/associated functions while excluding
  private declarations, tests, synthetic monomorphized items, and export-only
  private functions from re-exports; interfaces feed
  separate-compilation module/executable cache keys through own and direct
  import fingerprints plus an ordered dependency-trace closure (D135, D395),
  and are not yet consumed by linking (D129, D132, D133, D135). Generic
  templates are instantiated by whole-program monomorphization and each
  concrete instance is owned and emitted by the template's defining module
  while other module objects declare/call its stable symbol; interfaces carry
  no template bodies/digests or weak/linkonce symbols (D412); interfaces stay
  cache/fingerprint and artifact-validation metadata only, never linker input,
  and generic template body edits leave fingerprints unchanged unless public
  signatures/contracts change (D413). Persisted
  `iface-<key>` module artifacts use the canonical
  `octo-interface-artifact-v1` format carrying the rendered interface, its
  ordered `dep` closure trace, and an authenticating digest (D395). Imports
  may bind a qualifier alias with
  `import "relative/path.octo" as alias` or `import prelude as alias` (D131):
  the alias occupies the importing module's top-level namespace while the
  import keeps its existing unqualified public-name behavior (so user type
  names in annotations and match patterns remain unqualified/program-global).
  Qualified access resolves only public members of the aliased module:
  `alias.func(...)` (including generic/type arguments), `alias.CONST`,
  `alias.Struct(...)`, `alias.Struct.assoc(...)`, `alias.Enum.Variant(...)`,
  `alias.Enum.Unit`, and `alias.Enum.assoc(...)`, lowering to ordinary HIR
  calls/variants/literals; local variables and parameters shadow aliases,
  aliases used as values are `E0003`, missing or private qualified members are
  `E0003`, malformed aliases are `E0001`, and alias collisions with
  declarations/imports/other aliases/reserved or user type names are `E0008`.
  Alias-only imports, qualified type annotations, qualified `parallel_map`
  worker names, qualified `module.name` syntax, and globs are not part of
  D131. A `pub import` edge (with or
  without a local `as alias` qualifier) additionally re-exports the target
  module's public names to its own direct importers (D132): re-export closure
  follows only explicit `pub import` edges transitively, includes public
  structs/enums/functions (with their public methods/associated functions
  available through the re-exported type)/constants, excludes private
  declarations, export-only private functions, and externs, and keeps aliases
  module-local. Re-exported names participate in normal import visibility and
  collision checks (`E0008`); ordinary non-`pub` imports remain non-transitive.
  Missing files, cycles, empty/absolute paths, duplicate/reserved module
  names, and other import errors are `E0008` (D014, D109). Struct field
  visibility (`pub field`, D133) applies through re-exported types with the
  declaring module's visibility, is preserved by monomorphization, and appears
  in canonical interfaces as a `pub ` field marker (v3 format bump); public
  contract clause texts (`requires`/`ensures`, D215) render canonically in
  interfaces and participate in fingerprints (v4 format bump); the canonical
  rendered text round-trips through `ModuleInterface::parse` with format,
  ordering, fingerprint, and canonical-text validation (D216); D377 shares the
  deterministic digest through `schema.rs` and adds a versioned length-prefixed
  canonical value/record encoding for future artifacts; globs remain deferred.
  D409 keeps glob import syntax (`as *`) rejected by the parser with an
explicit `E0001` diagnostic and keeps user type names program-global
(there is no module-qualified type identity or glob expansion).
- No exceptions. `return`, `break`, and `continue` are the only non-local
  control flow in the first slice; `break`/`continue` outside a loop is
  diagnosed (`E0005`).
- Expressions support postfix `.field`, `[index]`, `.clone()`, and struct
  method calls `value.method(args)`, plus list literals `[...]`. `.clone()` is
  a compiler-recognized method restricted to place expressions (variable,
  field, or element chain). Struct and enum methods (D037, D040) are declared
  top-level as `def Type.method(self: Type | ref Type | mut ref Type, ...):`
  on a user struct or enum. A first parameter named `self` with the receiver
  struct or enum type declares an instance method; a dotted declaration
  without a leading `self` declares an associated function called as
  `Type.name(args)` (D041). Neither can be exported, `.clone()` is reserved,
  and associated functions share the `(Type, name)` namespace with methods
  and enum variants. Operator overloading (D044) dispatches `+ - * / % == !=
  < <= > >=` and unary `-`/`not` to ordinary instance methods named `op_add`,
  `op_sub`, `op_mul`, `op_div`, `op_mod`, `op_eq`, `op_ne`, `op_lt`, `op_le`,
  `op_gt`, `op_ge`, `op_neg`, and `op_not` when the left/unary operand is a
  user struct or enum. When built-in rules do not apply and there is no
  applicable forward method, a user struct/enum right operand may supply
  reverse methods `op_radd`, `op_rsub`, `op_rmul`, `op_rdiv`, `op_rmod`,
  `op_req`, `op_rne`, `op_rlt`, `op_rle`, `op_rgt`, and `op_rge` dispatch on
  the right type (`4 * vec`, D045). `and`/`or` overload through `op_and`/
  `op_or` on a user left operand with a `Bool` return, and reverse `op_rand`/
  `op_ror` on a user right operand when the left is `Bool` (D050, D053).
  Forward `op_and`/`op_or` calls with a `Bool` right parameter (by value,
  `ref`, or `mut ref`) short-circuit (D138): the left receiver is evaluated
  once first, then the right Bool operand once; `left and False`/`left or
  True` skip the method call and return the deciding Bool, otherwise the
  method receives `[receiver, operand]` (a moved/copied receiver value or a
  call-scoped reference to its variable, and a temporary or call-scoped
  reference for the operand). Forward `op_and`/`op_or` with a non-`Bool`
  operand stay eager ordinary calls, and borrow/move checking stays
  conservative as if the method call may run in source order. Reverse boolean
  calls with a `Bool` left parameter (by value, `ref`, or `mut ref`)
  short-circuit (D084/D087): the Bool left value is evaluated once,
  `False and value`/`True or value` skip the right receiver and method call
  and return the decided Bool, otherwise the right receiver evaluates and
  `op_rand`/`op_ror` receives `[receiver, left]` (a temporary for value
  parameters, a call-scoped reference to the variable for `ref`/`mut ref`).
  Built-in Int/Bool/Str rules take precedence, binary
  operator methods take self plus one operand, unary methods take self only,
  and comparison plus boolean operator methods must return `Bool`. Operator
  methods may declare method type parameters (with static trait bounds in
  D391) on concrete or generic owners
  (D127); type arguments are inferred by receiver-pattern and operand
  unification plus the expected result type (operator expressions have no
  explicit `[...]` syntax), and comparison/boolean templates must declare
  `Bool` while in-place templates must declare `self: mut ref T` and return
  `None` before substitution, and reverse in-place templates must declare a
  `mut ref` target parameter and return `None` before substitution. Without
  traits/bounds, an operator method body
  cannot apply built-in operators to a bare type parameter `T` (`E0004`). For
  a user struct/enum target, `+=`, `-=`,
  `*=`, `/=`, `%=` dispatch to in-place instance methods `op_iadd`,
  `op_isub`, `op_imul`, `op_idiv`, `op_imod` taking `self: mut ref T` plus
  one operand and returning `None`; built-in Int/Str compound rules stay
  non-overloadable (D046). When that in-place method is absent, D047 falls
  back to D044/D045 binary operator dispatch for `x op y` and desugars to
  `x = x op y` when the binary method returns the target type. When both
  target-owned in-place and binary fallbacks are absent, a user RHS type may
  supply reverse in-place methods `op_iradd`, `op_irsub`, `op_irmul`,
  `op_irdiv`, or `op_irmod` (D136) taking exactly two parameters (`self` with
  value/`ref`/`mut ref` receiver mode plus `target: mut ref L`) and returning
  `None`; signature errors are `E0004` with the expected
  `def Type.op_iradd(self: ..., target: mut ref ...)` style hint.
  Compound targets may be locals or field/list-element place chains rooted in
  a local or reference parameter (D137): the RHS evaluates before target index
  expressions, target indices evaluate once, in-place methods mutate the
  target through a call-scoped `mut ref` place (`OperatorCompoundPlace`
  forward/reverse in-place shapes), and binary fallbacks store the returned
  value back through ordinary place assignment (forward/reverse binary
  shapes); affine by-value target parameters are rejected as move-outs, and
  overloaded compound targets that are vector lanes remain rejected while
  built-in lane compound assignment is unchanged. For non-user targets (such
  as `Int`, `Bool`, `Str`, or `List[T]`) where the built-in compound rule
  does not apply, D136 reverse in-place dispatch takes precedence over the
  D079 fallback to a matching reverse binary method on a user RHS type
  (`op_radd`/`op_rsub`/`op_rmul`/`op_rdiv`/`op_rmod`), which desugars to
  `target = target op value` when that method returns the target type; both
  reverse fallbacks accept local and field/list-element place targets (D137).
  A
  missing `!=` falls back to
  `not (op_eq call)` (forward or reverse) when `op_eq`/`op_req` exists; an
  explicit `op_ne`/`op_rne` wins.
  Receiver modes reuse value/`ref`/`mut ref` rules (a `ref`/`mut ref` receiver
  requires a variable at the call site), and methods desugar to ordinary
  function calls with the receiver as the first argument. Reading fields and
  elements is non-owning; assignment targets may be place chains rooted in a
  variable or reference parameter (`p.x = v`, `xs[i] = v`, `b.inner.v = v`,
  `self.x = v` in methods, D038). A place assignment evaluates the RHS before
  target index expressions, drops the old affine value before storing, and is
  rejected for immutable-reference, borrowed, or moved roots. `mut ref`
  parameters/methods can mutate fields; value receivers mutate only their
  local copy. Compound assignment (D039) adds `+=`, `-=`, `*=`, `/=`, and
  `%=` for the same local/place targets (`x += 1`, `p.x -= 2`,
  `xs[i] *= 3`, `self.x += dx`); `Int` supports all five and `Str` supports
  `+=`. The RHS is evaluated before target index expressions, target indices
  are evaluated once, the old affine value is dropped after the new value is
  computed and before it is stored, and RHS operands are read non-moving like
  binary operands. Swap statements (D042) accept the exact reversed-place
  form `a, b = b, a` for locals and place chains; each target place is
  evaluated once (left then right), values exchange without drops or move-state
  changes, and swapping the same place is a no-op. Multi-target parallel
  assignment (D043) accepts `p1, p2, ... = e1, e2, ...` on existing locals and
  place chains; all RHS expressions are evaluated first into hidden temps,
  then target indices are evaluated left-to-right, then stores run
  left-to-right with ordinary drop/move semantics. Parenthesized tuple
  destructuring statements `(p1, p2, ...) = expr` (D206) require a
  parenthesized tuple pattern with at least two entries (identifiers, `_`, or
  nested tuple patterns), evaluate `expr` once, and bind fresh locals
  left-to-right; duplicate or already-declared names are rejected, wildcard
  leaves are dropped, and affine RHS tuples are consumed as a whole (moving
  elements into bound locals and rejecting partial moves out of place chains).
  D389 adds explicit `let name = expr` / `let name: Type = expr` fresh-local
  bindings and `let (p1, p2, ...) = expr` with the same tuple pattern and
  whole-tuple ownership rules; `let` never assigns to an existing visible
  name, rejects `let _`, and lowers to existing HIR `Assign`/`Destructure`.
  Unparenthesized D042/D043 forms are unchanged. Tuple `match` patterns
  (D207) match tuple scrutinees with parenthesized patterns (at least two
  entries), `_` wildcards, identifier bindings, `Int`/`Bool`/`Str` literals,
  and nested tuples; the scrutinee is evaluated once, literal tests select
  the arm through the existing control-flow path, the whole tuple is
  consumed into binding locals (dropping `_` leaves), and matrix-level
  reachability/exhaustiveness checks report unreachable arms and missing
  patterns (`E0007`) before lowering while shape/literal type errors are
  `E0004`; literal/negated integer patterns are supported. Enum/Option/Result
  matches stay variant-based, and D213 allows tuple patterns (including nested
  tuples and `_`) in variant fields such as `case Pair.P((a, b)):`, lowering
  each tuple field to a hidden field local plus an arm-prefix `Destructure`
  while arity/shape errors stay `E0004`; D217 adds optional tuple-match
  guards (`case Pattern if expr:`), which resolve in a scope containing the
  arm's pattern bindings, evaluate through a cloned scrutinee so a false guard
  falls through without consuming affine values, and exclude guarded arms
  from reachability coverage and exhaustiveness; non-Bool guards are `E0004`.
  D561 gates guarded tuple-arm binding extraction behind the arm's pattern
  tests so a failed variant test never reads payload fields from another
  variant or later drops undef affine bindings. D384 supports
  enum/Option/Result match guards too: each variant lowers once
  into hidden field locals, guarded arms clone the fields into scoped guard
  locals and chain `If`/`Block` lowering so a false guard keeps the original
  fields for the next arm of that variant, and guarded arms are excluded from
  duplicate/exhaustiveness coverage. D384 also adds tuple parameter patterns
  `(a, b): (T1, T2)` with a hidden parameter local plus body-prologue
  `Destructure`, fresh binding locals, duplicate/shape diagnostics, and
  rejection on exported/extern parameters and functions with clauses; local
  pattern bindings are D206 destructuring plus D389 explicit `let` bindings
  and `let` tuple patterns. D383 factors the usefulness matrix
  into the standalone `pattern.rs` module and adds `|` or-patterns inside tuple
  match patterns: alternatives must bind the same names at the same tuple
  positions (`E0004` otherwise), alternatives contribute to reachability and
  exhaustiveness coverage, and non-exhaustive diagnostics report a
  deterministic missing witness pattern. D385 adds top-level `|` alternatives
  on enum/Option/Result match arms: alternatives expand into per-variant arms
  sharing the arm guard/body semantics and must bind the same names at the same
  field positions with the same types (`E0004` otherwise). D390 adds
  enum/Option/Result variant patterns nested inside tuple match patterns:
  `None`, `Some(p)`, `Ok(p)`, `Err(p)` for builtins and `Enum.Variant(...)` /
  `Enum.Variant` for user enums (bare user variant names are `E0004` with a
  qualification hint), with nested tuple/`_` fields, discriminant tests via
  HIR/MIR `IsVariant`, payload extraction through synthesized per-slot
  variant matches, variant-aware `E0007` witnesses, and or-pattern merging
  over compatible variant alternatives. Reference patterns are explicitly
  rejected by the parser, partial affine moves stay rejected, and custom-index
  projections/compound/swap/parallel targets stay rejected by the recorded C5.4
  policy.
  Structural tuple
  values and numeric field places exist (D204), and D211 adds structural
  tuple equality (`==`/`!=`) for tuples whose elements are recursively
  `Int`/`Bool`/`Str` or tuples, and D212 adds lexicographic tuple ordering
  (`<`/`<=`/`>`/`>=`) for tuples whose elements are recursively `Int` or
  nested tuples of `Int`, while closures, traits, and dynamic dispatch are
  deferred beyond M3.
- Custom indexing (D128): for user struct/enum values with no built-in
  List/Vector rule, `value[index]` desugars to the ordinary instance method
  call `value.op_index_get(index)` (2 parameters, non-`None` return, receiver
  mode as declared) and `value[index] = new` for a variable receiver desugars
  to `value.op_index_set(index, new)` (3 parameters, `self: mut ref Owner`,
  `None` return), evaluating receiver then index then value through normal
  method-call semantics and generic inference/monomorphization. Key and value
  types are the method parameter types (including generic/`Str` keys), and
  built-in list/vector indexing keeps precedence. Custom index reads require
  a place base; protocol arity/receiver/return rules are checked on the
  declared template at use sites (`E0004`); custom index results are values,
  not places, so projections (`value[i].field`, `value[i][j]`, `.clone()`),
  compound assignment targets, and swap/parallel targets are rejected.

### 3.2 Types and values

- `Int`: 64-bit signed, with trapping overflow by default (including unary
  `-`, `INT64_MIN / -1`, and `INT64_MIN % -1`). `/` and `%` truncate toward
  zero (Rust/C semantics, not Python floor division). No arbitrary precision;
  explicit wrapping operations come later if needed.
- `Bool`, `Str` (owned UTF-8 string), `List[T]`.
- `Str` supports `+` concatenation and byte-wise `==`/`!=`; `len(s)` returns
  the byte length. `Bool` and `Str` have no ordering comparisons, and there
  are no implicit conversions (D007).
- `None`/unit for functions without a result.
- `Option[T]` and `Result[T, E]` are prelude enum-like types with unqualified
  constructors/patterns `Some`/`None` and `Ok`/`Err`. `Some(x)` infers its
  payload type; `None`, `Ok`, `Err`, and empty list literals need an expected
  type from an annotation, return type, or argument.
- User-defined `struct`s and `enum`s with `match`; enum values are inline
  aggregates, so recursive value types of infinite size are rejected.
- Top-level functions may declare type parameters (`def id[T](x: T) -> T`,
  D111); parameters are inferred from value/ref arguments and expected result
  types, and templates are monomorphized at the end of resolution into
  concrete functions (`name[Type, ...]`, symbols `<template_symbol>__<mangle>`)
  with depth/instance budgets. D122 adds generic instance methods and
  associated functions on concrete user structs/enums through the same
  inference/monomorphization pipeline. D123 adds explicit call-site type
  arguments in square brackets immediately before call parentheses
  (`f[Int, Str](args)`, `value.method[Int](args)`,
  `Type.name[Int](args)`): the list supplies every declared type parameter in
  declaration order (no partial/mixed lists), resolves in the current type
  scope including enclosing type parameters, and is carried on HIR calls so
  monomorphization instantiates calls whose type parameter is otherwise
  uninferable.
- User-defined generic data types (D126): `struct Name[T, ...]` and
  `enum Name[T, ...]` declare ordered type parameters validated against
  duplicates, built-ins, and user type names. Type annotations use
  `Name[Type, ...]` with the declared arity; constructors and variants may
  supply explicit type arguments (`Name[Int](args)`, `Variant[Type](args)`,
  `UnitVariant[Type]()`), infer them by unifying field/variant arguments, or
  infer them from an expected annotation/return/argument type (including
  `x: Maybe[Int] = Maybe.Empty`). Field access, variant patterns, match
  exhaustiveness, methods, associated functions, `.clone()`, and operator
  dispatch use the substituted concrete types; methods on generic owners keep
  the existing method-level generic inference and receiver unification.
  Resolver-stage `Ty::Generic`/`Ty::Param` templates are monomorphized into
  concrete synthetic nominal types (`Name$<canonical mangles>`) and the
  existing generic function/method instances before borrow checking, lowering,
  MIR, proof-lite, the interpreter, or LLVM; downstream stages never see a
  generic type form. Instances use the existing depth 16 and 256-instance
  budgets (shared with type instances), deterministic discovery order, and
  symbol collision checks; concrete user structs/enums keep the ordinary ABI
  classifier, so unsupported generic payloads at C/Rust/wasm boundaries still
  reject with `E0009` rather than widening. Direct or type-argument-
  transforming recursive generic value cycles (for example `Node[T]`
  containing `Node[List[T]]`) are rejected as infinite-size types while
  `List[...]` indirection is allowed. D127 extends the generic method pipeline
  to generic operator methods (`op_*`, `op_r*`, `op_i*`): dispatch infers
  method type parameters from the receiver pattern, the other operand, and the
  expected result type, preserves reverse evaluation order and boolean
  short-circuiting, and carries concrete type arguments on reverse-call and
  short-circuit HIR (`ReverseCall`, `ShortCircuitReverseCall`,
  `ShortCircuitForwardCall`) so monomorphization emits ordinary concrete
  instances. D391 adds nominal traits and static bounds: `trait Name:` declares
  method signatures with `self: Self`/`ref Self`/`mut ref Self` receivers
  (optionally generic, `def method[U: Trait](...)`, D392), `impl Trait for
  Type:` blocks implement them for concrete or generic user structs/enums in
  the trait or type module (`impl[T: Trait] Trait for Type[T]:`, one impl per
  trait/base type, exact signature match, no extra methods), and
  `[T: TraitA + TraitB]` bounds may appear on functions, methods, structs, and
  enums. Impl methods declare header parameters first (inheriting header
  bounds when omitted) followed by trait method type parameters. Bound
  receiver method calls resolve statically to a unique trait method (`E0004`
  on ambiguity) or explicitly through trait-qualified calls
  `Trait.method(receiver, ...)`/`Trait.method[T](...)` via HIR
  `Callee::TraitMethod`, and monomorphization checks every concrete type
  argument against the bounds (recursively through generic impl-target
  bounds) and rewrites the call to the concrete impl instance using receiver
  type arguments plus method type arguments (no dictionaries/runtime
  dispatch). Public declarations cannot expose private traits; interface v6
  records public traits (including generic method parameters), public-trait
  impl membership with generic target parameters/bounds, and bounded type
  parameters. Primitive/operator trait impls, blanket/overlapping impls,
  trait generics/associated types, qualified `alias.Trait` headers, and
  generic export/`main`/extern/ABI signatures remain deferred with `E0009`
  (D409 keeps that rejection until concrete-instance transport and general
  aggregate ABI families are decided); current status
  and forward-engineering guardrails are recorded in
  D106/D107/D126/D127/D391/D392, and the post-M4 order is in D107.
- Structural tuples (D204): parenthesized `(T1, T2, ...)` tuple types with at
  least two elements and left-to-right element order; tuple literals
  `(e1, e2, ...)` require a non-`None` value type per element and may nest.
  Tuples are `Copy` iff every element is `Copy`; moves, clones, and
  deterministic drops process elements left-to-right. Numeric field access
  `value.0` requires a place base (local, field, list element, or reference
  root) and participates in D038/D039/D042/D043 place targets; non-numeric or
  out-of-range fields are `E0003`, numeric fields are not callable, and
  single-expression parentheses remain grouping while one-element tuples are
  syntax errors. `.clone()` clones affine elements; parenthesized tuple
  destructuring statements are D206, tuple match patterns with
  pattern-matrix reachability/exhaustiveness are D207, tuple match guards are
  D217, tuple or-patterns are D383, tuple parameter patterns are D384,
  enum/Option/Result variant patterns inside tuple patterns are D390, and D211 adds
  `==`/`!=` over tuples whose elements are recursively `Int`, `Bool`, `Str`,
  or tuples (evaluating both tuple operands once, reading fields and comparing
  elements left-to-right; mismatched or unsupported element types are
  `E0004`), and D212 adds lexicographic `<`/`<=`/`>`/`>=` over tuples whose
  elements are recursively `Int` or tuples of `Int` (other element types are
  `E0004`). `print`/`len`, tuple `ref` elements, and tuple
  const/ABI/extern/export forms remain deferred.
- Fixed-width SIMD vectors (D114): `Vector[T, N]` with element type `Int` or
  `Bool` and literal lane count `1 <= N <= 16` (invalid element types/lane
  counts are `E0004`). Vectors are `Copy` inline values, usable in locals,
  parameters, structs/enums, lists, and generic function monomorphization,
  with no implicit scalar/vector conversion. Construction uses an expected
  type: `[e0, ..., eN-1]` must have exactly `N` elements, and
  `Vector.splat(x)` requires a vector expected type. Methods:
  `v.lane(i)`/`v.with_lane(i, x)` are runtime bounds-checked with
  `LaneOutOfBounds` (`vector lane index out of bounds`); D116 adds read-only
  lane indexing syntax `v[i]`, equivalent to `v.lane(i)` on any vector-valued
  expression, trapping at the `[` span; D117 makes `v[i]` an assignment place
  for locals, fields, list elements, and `ref`/`mut ref` roots (`v[i] = x`,
  `v[i] op= x`, swap/parallel targets) through a `Place::Lane` MIR place with
  the same bracket-span trap and vector load/modify/store lowering; D118 adds
  `len(v)`/`v.len()` (compile-time lane count `N`, argument evaluated once) and
  `v.reduce_min()`/`v.reduce_max()` for `Vector[Int, N]`; D119 adds
  `print(v)` rendering `[lane, ...]` under the output lock through a hidden
  runtime helper (conditional IR declaration); D120 adds lane-wise Int
  `min`/`max` and `reverse()` for any vector; `mask.any()`,
  `mask.all()`, `mask.select(a, b)`, and `v.reduce_add()` (checked
  left-to-right `Int` sum) work on matching masks/vectors. Built-in vector
  operators dispatch before user operator methods: same-type `Vector[Int, N]`
  supports checked lane-wise `+ - * / %` and unary `-`; `Vector[Bool, N]`
  supports non-short-circuit `and`/`or` and unary `not`; both support
  lane-wise `== !=` (with ordering for `Int`) producing `Vector[Bool, N]`.
  Mismatched lanes/elements, scalar-vector mixing, and unsupported lane
  operations are `E0004`. Vector values are otherwise outside proof-lite
  (contracts involving reductions/reverse/masks report `unknown`), except
  that `len(v)`/`v.len()` on a `Vector[T, N]` models the compile-time lane
  count `N` while evaluating the argument for side effects (D252), and
  vector literals retain modeled elements so constant in-bounds `v[i]` / `v.lane(i)`
  reads exactly select the element with receiver-first side-effect order and
  deferred plain-local receiver refresh after index mutations (D253), and
  literal vector operations `reverse`, `with_lane`, `reduce_add`/`reduce_min`/
  `reduce_max`, lane-wise `min`/`max`, `any`/`all`, and `select` evaluate
  modeled operands with symbolic integer sums and constant lane reductions
  while keeping symbolic min/max, out-of-bounds lanes, and parameter-backed
  vectors out of fragment (D254), and lane-wise vector unary/binary operators
  (`+ - * / %`, unary `-`, `and`/`or`, unary `not`, lane-wise `== != < <= > >=`
  and boolean masks) combine modeled literal lanes recursively with `all`/`any`
  reducing lane boolean formulas (D255), and symbolic lane indices on modeled
  literal vectors use the same exact conditional selection and non-trapping
  `0 <= index < N` bounds as literal lists (D256), and constant lane place
  writes update modeled literal vector elements (including nested struct
  fields and later symbolic lane reads) while symbolic lane write targets and
  unmodeled vectors stay out of fragment (D257); fixed-lane vector literals
  are also selectable aggregate leaves inside literal list/nested-list/struct/
  enum selection, sharing the 256-node selection budget with exact lane-arity
  shape checks (D410); a failed subexpression that
  may mutate locals stays out of fragment. Fixed-width scalar vectors `Vector[Int|Bool, N]` (`1..=16`) have a C ABI
  mapping (D415): standalone extern/export values and C-ABI list elements use
  a named `%T.CVector_<N> = type { i64, ... }` aggregate of `N` `i64` words
  with `Bool` lanes normalized to `0`/`1` in both directions; D421 also admits
  them as `Option`/`Result` payloads and their C-ABI list rows; other vector
  element types, lane counts outside `1..=16`, nested vector options/results,
  and native Rust ABI vector signatures remain rejected (`E0009`). LLVM lowers them to
  `<N x i64>`/`<N x i1>` through the D112 typed IR primitives (with checked
  vector overflow intrinsics only when used). No floats, tensors, dynamic
  widths, vector slices/arbitrary swizzles, or automatic vectorization
  guarantees are added (D116 adds `v[i]` reads, D117 adds `v[i]` assignment
  places, D118 adds vector length/min/max, D119 adds vector print, and D120
  adds lane-wise min/max and `reverse()`); D115 adds
  only the structured `parallel_map` execution-parallelism builtin, and
  further execution-parallelism/GPU/Burn-style surfaces remain staged behind
  later decisions.
- Pure compile-time constants (D113): `const NAME: Type = expr` and
  `pub const NAME: Type = expr` are top-level declarations with scalar
  `Int`, `Bool`, or `Str` annotations. Their pure expressions support
  literals, unary `-`/`not`, binary arithmetic/comparison/equality/boolean/
  string-concatenation operators with ordinary typing rules, parentheses,
  and references to visible constants (own-module constants plus directly
  imported `pub const`). Evaluation is acyclic and checked at compile time
  (64-bit signed overflow and division/modulo by zero are `E0010`; `and`/`or`
  short-circuit). Valid constants appear as `hir::ConstDef` metadata and are
  substituted as literals at each use site before borrow checking, so no
  runtime constant symbols exist and downstream stages keep their semantics.
  Constants share the per-module top-level namespace (`E0003` duplicates,
  `E0008` import conflicts); invalid annotation types, non-constant
  expressions, unknown constants, cycles, and checked arithmetic failures
  are `E0010`, while annotation/value mismatches are `E0004`. Generic consts,
  collection/user-type constants, calls/control flow, and all higher
  meta-programming levels remain deferred.
- Reflection schema (D459): C2.1 defines a closed versioned declaration
  metadata schema (`octo-reflect-v1`) in `meta.rs` over top-level
  declarations. `DeclInfo`, `FieldInfo`, `VariantInfo`, `MethodInfo`, and
  `AttrInfo` carry declaration names, type spellings, visibility, spans, and
  declared attributes only; function/test bodies, constant expressions, and
  contract clauses are excluded. Declarations are ordered by source span and
  encoded through `schema::CanonicalRecord` with fixed field order and a
  deterministic digest; `octo-dev reflect <file>` prints the schema without
  following imports or resolving names. Attributes remain rejected by the
  resolver and no reflection syntax, derive expansion, or runtime behavior is
  added.
- Pure meta evaluator foundation (D460): `meta.rs` defines deterministic
  `MetaExpr`/`MetaValue` trees, `MetaLimits` (`steps`, `memory_cells`,
  `output_nodes`, `recursion_depth`), `MetaError`, and `evaluate_meta` over
  `Int`/`Bool`/`Str`/list/tuple/record values. Evaluation uses checked 64-bit
  arithmetic, checked division/remainder, short-circuit `and`/`or`, branching,
  list/tuple indexing, record field access, structural equality, and scalar
  ordering; failures report the cause or limit name with the deterministic
  evaluation stack. Syntax values, declaration-metadata queries, quote/splice,
  caches, and source syntax remain deferred to later C2.2 decisions.
- Meta declaration-metadata queries (D461): `evaluate_meta_with_context`
  accepts a `MetaContext` carrying an optional `ReflectionSchema` and
  `MetaCapabilities { private_declarations }`. `MetaExpr::Decl { name, kind,
  field }` queries the closed metadata fields `exists`, `kind`, `visible`,
  `field_count`, `variant_count`, `method_count`, `attribute_count`,
  `attribute_names`, `field_names`, `variant_names`, and `method_names`,
  filtered by optional `DeclKind`; the `*_names` queries return ordered
  `List[Str]` values with empty lists for absent declarations or empty sets,
  and `type_params`/`param_names`/`field_types`/`param_types` return ordered
  `List[Str]`, `attribute_args`/`variant_field_types` return ordered
  `List[List[Str]]`, `method_type_params`/`method_param_names`/
  `method_param_types` return ordered `List[List[Str]]` and `method_rets`
  returns ordered `List[Str]`, `ret`/`ty`/`impl_trait`/`impl_target` return
  `Str` (empty when absent), `line`/`col`/`source` return the declaration's
  1-based source position and source-table index as `Int` (0 when absent), and
  `field_attribute_names`/`variant_attribute_names`/
  `method_attribute_names` return ordered per-member `List[List[Str]]`
  attribute names while `field_attribute_args`/`variant_attribute_args`/
  `method_attribute_args` return ordered per-member
  `List[List[List[Str]]]` canonical argument spellings (D502, D521).
  Private declarations are
  treated as absent unless the private-declarations capability is enabled, and
  querying without a schema context is a deterministic `MetaError`. No source
  syntax, resolver acceptance, or compiler pipeline hook is added.
- Pure meta builtins (D462): `MetaExpr::Builtin` calls a closed builtin set
  with deterministic arity checking before argument evaluation: `len` over
  `Str` (byte length), `List`, `Tuple`, or `Record`; `abs` over `Int` with
  checked overflow; and `min`/`max` over two `Int`, `Bool` (`false` before
  `true`), or `Str` (UTF-8 byte order) operands. Arity, type, and
  overflow failures use deterministic `MetaError` variants with eval stacks;
  no source-visible meta syntax or compiler pipeline hook is added.
- Pure meta string builtins (D476): `to_str` converts an `Int` (decimal) or
  `Bool` (`true`/`false`) to `Str` and passes `Str` through unchanged; `contains`
  performs byte substring search over two `Str` operands. Both keep
  arity-before-arguments checking and deterministic `ArityMismatch`/
  `TypeMismatch` diagnostics with eval stacks.
- Pure meta repeat and emptiness builtins (D498): `repeat` concatenates a
  `Str` operand a non-negative `Int` number of times (zero or negative count
  yields the empty string) after checking predicted `memory_cells` accounting;
  `is_empty` reports whether a `Str`, `List`, `Tuple`, or `Record` operand is
  empty. Both keep arity-before-arguments checking and deterministic
  `ArityMismatch`/`TypeMismatch`/`Limit` diagnostics with eval stacks.
- Pure meta character and parsing builtins (D499): `chars` splits a `Str`
  operand into ordered one-character `Str` scalar values; `parse_int` parses a
  `Str` operand as a signed decimal `Int` (optional leading `+`/`-` and ASCII
  digits only), reporting deterministic `TypeMismatch` for malformed spellings
  and `ArithmeticOverflow` for out-of-range values. Both keep
  arity-before-arguments checking and deterministic diagnostics with eval
  stacks.
- Pure meta range and reverse builtins (D503): `range` builds the ordered
  `Int` list from a start value up to an exclusive end value (empty when the
  end is not greater than the start) after predicting result `memory_cells`
  accounting; `reverse` reverses a `Str` by scalar values or a `List` by
  element order. Both keep arity-before-arguments checking and deterministic
  `ArityMismatch`/`TypeMismatch`/`Limit` diagnostics with eval stacks.
- Pure meta list slicing and concatenation builtins (D504): `slice` returns the
  `List` elements in `[start, end)` for `Int` bounds with
  `0 <= start <= end <= len` (violations report deterministic
  `IndexOutOfBounds`); `concat` concatenates two `List` operands after
  `memory_cells` accounting. Both keep arity-before-arguments
  checking and deterministic diagnostics with eval stacks.
- Pure meta list search builtin extension (D505): `contains` also reports
  whether a `List` operand contains an element structurally equal to the
  second operand, and `index_of` also returns the first matching `List` element
  index (or `-1`); `Str` substring/byte-offset behavior and
  arity-before-arguments checking stay unchanged.
- Pure meta reverse search builtin (D522): `last_index_of` returns the last
  matching `List` element index or the last `Str` byte offset (or `-1` when
  absent), with an empty `Str` needle returning the byte length; `List`
  elements compare by structural equality and arity/type diagnostics keep
  deterministic eval stacks.
- Pure meta occurrence counting builtin (D523): `count` returns the number of
  non-overlapping `Str` substring matches (empty needle returns `0`) or the
  number of `List` elements structurally equal to the second operand; arity
  is checked before arguments and type diagnostics keep deterministic eval
  stacks.
- Pure meta list extremum builtins (D524, D528): `minimum` and `maximum`
  return the minimum or maximum element of a homogeneous `List[Int]`,
  `List[Bool]` (`false` before `true`), or `List[Str]` (UTF-8 byte order)
  operand; empty lists report `IndexOutOfBounds` and non-list, mixed, or
  non-primitive operands report deterministic `TypeMismatch` diagnostics with
  eval stacks.
- Pure meta list sorting builtin (D507): `sort` returns a new ascending
  `List` for homogeneous `Int`, `Bool` (`false` before `true`), or `Str`
  (UTF-8 byte order) operands after predicting result `memory_cells`
  accounting; an empty list sorts to itself, and mixed or non-primitive
  element types report deterministic `TypeMismatch`. Arity-before-arguments
  checking and deterministic diagnostics with eval stacks stay unchanged.
- Pure meta list repetition extension (D508): `repeat` also repeats a
  `List` operand's elements a positive `Int` number of times (zero or
  negative count or an empty list yields `[]`), checking predicted
  `memory_cells` and list-size overflow before allocation, with deterministic
  `ArityMismatch`/`TypeMismatch`/`Limit` diagnostics.
- Pure meta Int list fold builtins (D509): `sum` and `product` fold a
  `List` of `Int` values with checked 64-bit addition or multiplication
  (empty lists yield `0` and `1`), reporting deterministic
  `ArithmeticOverflow` on overflow and `TypeMismatch` for non-`Int`
  elements or non-list operands, keeping arity-before-arguments checking
  and deterministic diagnostics with eval stacks.
- Pure meta list deduplication builtin (D510): `dedup` returns a new `List`
  keeping the first occurrence of each structurally equal element in order;
  non-list operands report deterministic `TypeMismatch`, keeping
  arity-before-arguments checking and deterministic diagnostics with eval
  stacks.
- Pure meta record access builtins (D511): `keys` returns the ordered field
  names of a `Record` as a `List` of `Str`, and `values` returns the field
  values in the same field order as a `List`; non-record operands report
  deterministic `TypeMismatch`, keeping arity-before-arguments checking and
  deterministic diagnostics with eval stacks.
- Pure meta list flattening builtin (D512): `flatten` concatenates one
  nesting level of a `List` of `List` values in order after predicting
  result `memory_cells` accounting; non-list elements or non-list operands
  report deterministic `TypeMismatch`, keeping arity-before-arguments
  checking and deterministic diagnostics with eval stacks.
- Pure meta list pairing builtin (D513): `zip` pairs two equal-length
  `List` operands into a `List` of two-element `Tuple` values in order
  after predicting result `memory_cells` accounting; unequal lengths and
  non-list operands report deterministic `TypeMismatch`, keeping
  arity-before-arguments checking and deterministic diagnostics with eval
  stacks.
- Pure meta Int bound and sign builtins (D514): `clamp` bounds an `Int` to a
  closed `[lo, hi]` interval (reporting deterministic `TypeMismatch` when
  `lo > hi`), and `sign` returns `-1`, `0`, or `1` for negative, zero, or
  positive `Int` values; non-`Int` operands report deterministic
  `TypeMismatch`, keeping arity-before-arguments checking and deterministic
  diagnostics with eval stacks.
- Pure meta string slicing and concatenation extensions (D515): `slice`
  also returns the character-index half-open `[start, end)` substring of a
  `Str` operand (`0 <= start <= end <= char_count`, violations report
  deterministic `IndexOutOfBounds` with the char length), and `concat` also
  concatenates two `Str` operands after predicting result `memory_cells`
  accounting; mixed List/Str operand combinations report deterministic
  `TypeMismatch`.
- Pure meta endpoint access builtins (D516): `first` and `last` return the
  first or last element of a `List` operand (or character of a `Str`
  operand); empty operands report deterministic `IndexOutOfBounds`
  (index 0, length 0) and non-list/non-string operands report deterministic
  `TypeMismatch`, keeping arity-before-arguments checking and deterministic
  diagnostics with eval stacks.
- Pure meta take and drop builtins (D531): `take` returns the first `count`
  elements of a `List` operand or characters of a `Str` operand clamped to
  the length (non-positive count yields the empty value), and `drop` returns
  the remaining elements or characters after the first `count` clamped to the
  length (non-positive count yields the whole value); results check predicted
  `memory_cells` before allocation and non-List/non-Str or non-`Int` count
  operands report deterministic `TypeMismatch` with eval stacks.
- Pure meta record key access builtins (D532): `has_key` reports whether a
  `Record` operand contains a field named by a `Str` key, and `get_or`
  returns the value of the named field or a supplied default value when the
  key is absent; non-record or non-`Str` key operands report deterministic
  `TypeMismatch` with eval stacks, keeping arity-before-arguments checking.
- Pure meta list extremum index builtins (D533): `minimum_index` and
  `maximum_index` return the first index of the minimum or maximum element of
  a homogeneous `List[Int]`, `List[Bool]` (`false` before `true`), or
  `List[Str]` (UTF-8 byte order) operand; empty lists report
  `IndexOutOfBounds` and non-list, mixed, or non-primitive operands report
  deterministic `TypeMismatch` diagnostics with eval stacks.
- Pure meta whitespace splitting builtin (D534): `split_whitespace` splits a
  `Str` operand on Unicode whitespace runs into an ordered `List[Str]`,
  dropping empty segments so empty or whitespace-only input yields `[]`;
  results check predicted `memory_cells`, and non-`Str` operands report
  deterministic `TypeMismatch` with eval stacks.
- Pure meta character-class predicate builtins (D535): `is_digit` reports
  whether a `Str` operand is non-empty and consists only of ASCII digits, and
  `is_alpha` reports whether a `Str` operand is non-empty and consists only of
  ASCII alphabetic characters; non-`Str` operands report deterministic
  `TypeMismatch` diagnostics with eval stacks.
- Pure meta list partitioning builtins (D537): `chunks` splits a `List`
  operand into ordered non-overlapping `List` chunks of a positive `Int` size
  with a shorter final chunk when needed, and `windows` returns ordered
  overlapping `List` windows of that size (no windows when the size exceeds
  the length); empty lists yield `[]`, results check predicted `memory_cells`,
  and non-list operands, non-`Int` sizes, or non-positive sizes report
  deterministic `TypeMismatch` diagnostics with eval stacks.
- Pure meta all-occurrences builtin (D538): `find_all` returns the ordered
  `List[Int]` of non-overlapping `Str` byte offsets matching a second `Str`
  needle (empty needle yields `[]`) or of structurally equal `List` element
  indices for a List plus value operand; results check predicted
  `memory_cells`, arity is checked before arguments, and invalid operand kinds
  report deterministic `TypeMismatch` diagnostics with eval stacks.
- Pure meta string padding builtins (D539): `pad_start` and `pad_end` take a
  `Str` operand, an `Int` target width, and a `Str` fill, returning the text
  unchanged when its character length already meets the width or the fill is
  empty, and otherwise prepending or appending repeated/truncated fill
  characters to reach the target width after checking predicted
  `memory_cells`; invalid operand kinds report deterministic `TypeMismatch`
  diagnostics with eval stacks.
- Pure meta byte access builtin (D540): `bytes` returns the ordered `List[Int]`
  of UTF-8 byte values (0–255) of a `Str` operand after checking predicted
  `memory_cells`; non-`Str` operands report deterministic `TypeMismatch`
  diagnostics with eval stacks.
- Pure meta byte decoding builtin (D541): `from_bytes` decodes a `List[Int]` of
  byte values in `0..=255` as UTF-8 into a `Str` operand after validating
  both byte ranges and UTF-8 well-formedness and checking predicted
  `memory_cells`; non-list operands, out-of-range or non-`Int` elements, and
  invalid UTF-8 report deterministic `TypeMismatch` diagnostics with eval
  stacks.
- Pure meta member-position queries (D542): declaration-metadata queries
  `field_lines`/`field_cols`, `variant_lines`/`variant_cols`, and
  `method_lines`/`method_cols` return ordered `List[Int]` source line and
  column lists for each declaration member (empty lists when the declaration
  has no members or is absent), following the existing visibility capability
  and `MissingContext` rules.
- Pure meta character-class predicate extensions (D543): `is_space` reports
  whether a `Str` operand is non-empty and consists only of Unicode whitespace
  characters, and `is_alnum` reports whether a `Str` operand is non-empty and
  consists only of ASCII alphanumeric characters; non-`Str` operands report
  deterministic `TypeMismatch` diagnostics with eval stacks.
- Pure meta ordering builtins (D545): `compare` takes two `Int`, `Bool`, or
  `Str` operands of one kind and returns `-1`/`0`/`1` using numeric,
  `false`-before-`true`, or UTF-8 byte ordering, and `between` takes a value,
  an inclusive lower bound, and an inclusive upper bound of one kind and
  reports whether the value lies within the bounds; mixed kinds report
  deterministic `TypeMismatch` diagnostics with eval stacks.
- Pure meta splitting builtins (D547): `split_at` takes a `Str` or `List` and
  an `Int` index and returns a two-element `Tuple` of the left and right
  values (character index for `Str`, element count for `List`; negative or
  greater-than-length indices report `IndexOutOfBounds`), and `lines` splits a
  `Str` on newline boundaries, strips a trailing carriage return from each
  line, and omits a final empty line when the input ends with a newline; both
  check predicted `memory_cells` and report deterministic `TypeMismatch`
  diagnostics with eval stacks for invalid operand kinds.
- Pure meta descending sort builtin (D548): `sort_desc` sorts a homogeneous
  `List` of `Int`, `Bool`, or `Str` values into a new descending `List` using
  numeric, `false`-before-`true`, or UTF-8 byte ordering, checking predicted
  `memory_cells` and reporting deterministic `TypeMismatch` diagnostics with
  eval stacks for non-list or mixed-kind operands.
- Pure meta positional access builtins (D549): `at` takes a `List` or `Str`
  and an `Int` index and returns the element or one-character `Str` at that
  position, reporting `IndexOutOfBounds` for negative or greater-than-or-equal
  indices, and `remove_at` returns a new `List` or `Str` without the element or
  character at that same checked position while checking predicted
  `memory_cells`; invalid operand kinds report deterministic `TypeMismatch`
  diagnostics with eval stacks.
- Pure meta sortedness builtins (D550): `is_sorted` reports whether a
  homogeneous `List` of `Int`, `Bool`, or `Str` values is in non-decreasing
  order, and `is_sorted_desc` reports whether it is in non-increasing order,
  using numeric, `false`-before-`true`, or UTF-8 byte ordering; empty and
  single-element lists are both sorted, and non-list or mixed-kind operands
  report deterministic `TypeMismatch` diagnostics with eval stacks.
- Pure meta list rotation builtins (D551): `rotate_left` and `rotate_right`
  take a `List` and an `Int` count and return a new `List` rotated left or
  right by the count modulo the list length (negative counts rotate the
  opposite direction; empty lists stay empty), checking predicted
  `memory_cells` and reporting deterministic `TypeMismatch` diagnostics with
  eval stacks for invalid operand kinds.
- Pure meta string affix stripping builtins (D552): `strip_prefix` and
  `strip_suffix` take two `Str` operands and return the first text with the
  matching leading or trailing affix removed, or unchanged when the affix does
  not match (empty affixes match and leave the text unchanged), checking
  predicted `memory_cells` and reporting deterministic `TypeMismatch`
  diagnostics with eval stacks for invalid operand kinds.
- Pure meta index enumeration builtin (D553): `enumerate` takes a `List` and
  returns a new `List` of two-element `Tuple` values pairing each zero-based
  `Int` index with its element in order, checking predicted `memory_cells` and
  reporting deterministic `TypeMismatch` diagnostics with eval stacks for
  non-list operands.
- Pure meta matrix transpose builtin (D554): `transpose` takes a `List` of
  equal-length `List` rows and returns a new `List` of `List` columns, where
  an empty outer list or empty rows yield `[]`, checking predicted
  `memory_cells` and reporting deterministic `TypeMismatch` diagnostics with
  eval stacks for non-list operands, non-list rows, or ragged rows.
- Pure meta list interspersion builtin (D555): `intersperse` takes a `List`
  and any separator value and returns a new `List` with the separator inserted
  between adjacent elements (empty and single-element lists are returned as new
  copies without a separator), checking predicted `memory_cells` and reporting
  deterministic `TypeMismatch` diagnostics with eval stacks for non-list
  operands.
- Pure meta Unicode scalar conversion builtins (D557): `ord` takes a
  single-character `Str` operand and returns its Unicode scalar value as an
  `Int`, and `chr` takes an `Int` holding a valid Unicode scalar value
  (rejecting negative, out-of-range, and surrogate code points) and returns a
  one-character `Str` after checking predicted `memory_cells`; invalid operand
  kinds and malformed character arity/values report deterministic
  `TypeMismatch` diagnostics with eval stacks.
- Pure meta boolean parsing builtin (D558): `parse_bool` accepts exactly the
  `Str` spellings `true` and `false` and returns the matching `Bool` value,
  keeping arity-before-arguments checking and reporting deterministic
  `TypeMismatch` diagnostics with eval stacks for other spellings or non-`Str`
  operands.
- Pure meta case-predicate builtins (D560): `is_lower` and `is_upper` take one
  non-empty `Str` operand and return `Bool` reporting whether every character
  is Unicode lowercase or uppercase respectively, keeping
  arity-before-arguments checking and reporting deterministic `TypeMismatch`
  diagnostics with eval stacks for non-`Str` operands.
- Pure meta ASCII predicate builtin (D562): `is_ascii` takes one non-empty
  `Str` operand and returns `Bool` reporting whether every character is ASCII,
  keeping arity-before-arguments checking and reporting deterministic
  `TypeMismatch` diagnostics with eval stacks for non-`Str` operands.
- Pure meta integer `gcd`/`lcm` builtins (D563): `gcd(a, b)` returns the
  non-negative greatest common divisor (zero for `(0, 0)`) and `lcm(a, b)`
  returns the least common multiple (zero when either operand is zero), with
  magnitude-derived results that report deterministic `ArithmeticOverflow`
  when they exceed `Int` range and `TypeMismatch`/`ArityMismatch` diagnostics
  with eval stacks for invalid operands and arities.
- A repository-only `octo-dev meta-eval <file> <expression>
  [--private] [--cached]` command (D500, D544) decodes one canonical
  `octo-meta-expr-v1` expression, evaluates it against the file's reflection
  schema with the default deterministic budgets, and prints deterministic
  `schema:`, `module:`, `private:`, and canonical `value:` lines without
  source syntax or compiler pipeline hooks; `--cached` adds a `cache:`
  line reporting `hit`/`miss`/`disabled` through the shared evaluation cache.
- Repository-only `octo-dev meta-manifest <file> <position:expr>...`
  (D517) decodes ordered canonical `octo-meta-expr-v1` splice requests
  (`decl`/`field`/`variant`/`method` positions), builds and validates the
  canonical `octo-meta-manifest-v1` expansion manifest against the file's
  reflection schema with default deterministic budgets, and prints
  deterministic `manifest:`, `schema:`, `module:`, `schema_digest:`,
  `expansions:`, `digest:`, and canonical `canonical:` lines without
  source syntax or compiler pipeline hooks.
- Pure meta list prefix and suffix extensions (D519): `starts_with` and
  `ends_with` also report whether a `List` operand begins or ends with the
  structurally equal element sequence of a second `List` operand (empty
  prefix/suffix always matches and longer operands are `false`), keeping
  the `Str` byte prefix/suffix behavior, arity-before-arguments checking,
  and deterministic `TypeMismatch` diagnostics with eval stacks.
- Typed meta syntax values (D463): `MetaSyntax { kind, provenance, binders,
  spans }` carries closed `MetaSyntaxKind` values (`Decl`/`Field`/`Variant`/
  `Method`/`Expr`/`Type`), `MetaSyntaxProvenance` distinguishing definition
  site, call site, and numbered expansion, `MetaSyntaxBinder` origins
  distinguishing definition-site and call-site binders, and source spans.
  `MetaHygiene` provides deterministic monotonic counters, expansion
  provenance, and valid generated identifier spellings
  (`__octo_<def|call>_<base>_<counter>`) for future hygienic expansion; syntax
  values participate in meta equality/budget cell+node accounting
  (`2 + binders + spans` cells, `1 + binders + spans` nodes). Quote/splice and
  source syntax remain deferred.
- Meta splice validation (D465): `MetaSplicePosition` closes the splice
  positions to declaration positions (`Decl`/`Field`/`Variant`/`Method`), and
  `MetaExpr::Splice { position, value }` accepts only a `Syntax` value whose
  `MetaSyntaxKind` matches the position's expected kind, returning the syntax
  value unchanged. Non-syntax operands are deterministic type errors and
  mismatched kinds produce `MetaError::SpliceMismatch` with expected/actual
  kinds and the eval stack; expression splice positions and host expansion
  insertion remain deferred.
- Meta hygienic syntax renaming (D466): `MetaExpr::Hygiene { value }` requires
  a `Syntax` value (non-syntax operands are deterministic type errors) and
  returns a copy whose provenance is `Expansion(n)` from the evaluator's
  deterministic hygiene counter and whose binders are renamed in order through
  `MetaHygiene::fresh_name` using each binder's origin, while kind and spans
  are preserved. Separate expansions of the same syntax value receive
  distinct counters and therefore distinct binder names, avoiding capture;
  repeat top-level evaluations reset counters and are identical. Host
  expansion insertion and source syntax remain deferred.
- Meta expansion manifest (D467): `MetaExpansion { position, syntax }` and
  `MetaExpansionManifest { module, schema_digest, expansions }` encode accepted
  declaration-position splice results through the versioned canonical record
  `octo-meta-manifest-v1` (fields: module, schema digest, ordered expansions
  with position, kind, provenance, expansion id, binders, and spans) and expose
  `digest_hex` for deterministic cache-key material. Order, provenance ids,
  binder order/origins, and spans all affect the digest; manifest storage,
  validation against cached artifacts, and host insertion remain deferred.
- Meta manifest validation (D469): `MetaExpansionManifest::validate_against`
  checks a cached manifest against a `ReflectionSchema` without re-evaluating
  expansions: a schema-digest mismatch yields
  `MetaManifestError::SchemaDigestMismatch { manifest, schema }`, and the first
  entry whose `MetaSyntaxKind` differs from its position's expected kind yields
  `MetaManifestError::PositionMismatch { index, position, expected, actual }`;
  both errors render deterministically, and schema-digest validation runs
  before position checks. Manifest storage and host insertion remain deferred.
- Meta manifest construction (D470): `MetaSpliceRequest { position, expr }`
  and `build_meta_expansion_manifest(module, schema, requests, limits)`
  evaluate ordered declaration-position splice requests under one deterministic
  evaluator carrying the supplied reflection schema (so declaration-metadata
  queries see the schema) and shared monotonic hygiene counters, with
  cumulative step/memory/recursion budgets and a cumulative output-node budget
  reported on `Limit { limit: OutputNodes, stack: ["<manifest>"] }`. Each
  accepted splice becomes a `MetaExpansion` in request order, and the returned
  manifest carries the schema digest; splice errors propagate with their
  deterministic stacks, and repeat calls are identical.
- Canonical record decoding (D472): `CanonicalRecord::decode` and
  `CanonicalValue::decode` strictly parse the versioned canonical wire format
  (`v:<len>:<version>;`, `i:`, `b:`, `s:`, `x:`, `l:`, `r:` with `f:` fields)
  and reject malformed tags, bad lengths, invalid integers/booleans/hex/UTF-8,
  truncated input, and trailing bytes with deterministic
  `CanonicalDecodeError { offset, message }` rendering
  (`canonical decode error at byte N: ...`). Valid records round-trip to
  identical bytes and enable validating cached expansion manifests and other
  canonical artifacts.
- Meta manifest cache (D473): `MetaExpansionManifest::decode_canonical`
  strictly decodes the canonical manifest record and rejects malformed or
  non-canonical encodings with `MetaManifestDecodeError`
  (`Canonical`/`Structure`, empty module encodes absent module).
  `store_meta_expansion_manifest_in` validates a manifest against a schema,
  writes `<root>/meta-manifests/<manifest-digest>.octo-meta`, and
  `load_meta_expansion_manifest_from` treats missing, corrupt,
  digest-mismatched, or schema-stale entries as cache misses (invalid digest
  arguments error). The `store_cached_meta_expansion_manifest`/
  `load_cached_meta_expansion_manifest` wrappers resolve the shared cache root
  through `OCTO_CACHE`/`OCTO_CACHE_DIR`/`XDG_CACHE_HOME`/`HOME` and return
  `None` when caching is disabled.
- Canonical meta values (D475): `MetaValue::canonical_record`/
  `encode_canonical`/`decode_canonical` encode and strictly decode
  `octo-meta-value-v1` artifacts with tagged records for `int`/`bool`/`str`/
  `list`/`tuple`/`record`/`syntax` values (ordered record fields, syntax
  kind/provenance/expansion-id/binders/spans matching the manifest encoding
  conventions) and deterministic `MetaValueDecodeError`
  (`Canonical`/`Structure`) rendering. Decoding validates field names/order,
  value types, enum spellings, provenance/expansion-id pairing, span ranges,
  and re-encode equality, enabling canonical meta value caching.
- Canonical meta value cache (D477): `MetaValue::digest_hex` derives a
  content digest from the canonical meta value record, and
  `store_meta_value_in`/`load_meta_value_from` store and load
  `<root>/meta-values/<digest>.octo-value` entries. Loads treat missing,
  corrupt, or digest-mismatched entries as cache misses and reject malformed
  digest arguments; `store_cached_meta_value`/`load_cached_meta_value`
  resolve the shared cache root through
  `OCTO_CACHE`/`OCTO_CACHE_DIR`/`XDG_CACHE_HOME`/`HOME` and return `None`
  when caching is disabled.
- Canonical meta expressions (D479): `MetaExpr::canonical_record`/
  `encode_canonical`/`decode_canonical` encode and strictly decode
  `octo-meta-expr-v1` records for every expression variant (`int`/`bool`/
  `str`/`list`/`tuple`/`record`/`unary`/`binary`/`if`/`list_index`/
  `tuple_index`/`record_field`/`decl`/`builtin`/`syntax`/`splice`/
  `hygiene`) with enum spellings, embedded syntax values, decimal-text
  tuple indices, and re-encode equality; `digest_hex` derives deterministic
  cache-key material and failures render through `MetaExprDecodeError`
  (`Canonical`/`Structure`).
- Cached meta evaluation (D480): `evaluate_cached_meta`/
  `evaluate_cached_meta_with_context` read and write
  `<root>/meta-evals/<key>.octo-eval` records (`octo-meta-eval-v1`) keyed by
  the canonical expression digest, schema digest, `private_declarations`
  capability, and all four limits; stored canonical meta values are decoded
  strictly, and missing/corrupt/stale/mismatched entries are cache misses
  followed by fresh evaluation and storage. Evaluation failures are never
  cached, explicit-root `evaluate_cached_meta_with_context_in` and
  store/load helpers are exposed for tests, and caching-disabled shared-root
  calls evaluate uncached. `evaluate_cached_meta_with_context_status` (D544)
  reports `None`/`Some(true)`/`Some(false)` for disabled/hit/miss evaluation
  so the repository-only `octo-dev meta-eval --cached` command can print a
  deterministic `cache:` status line.
- Cached meta manifest builds (D481): `build_cached_meta_expansion_manifest`
  and explicit-root `build_cached_meta_expansion_manifest_in` key
  `octo-meta-manifest-build-v1` entries at
  `<root>/meta-manifest-builds/<key>.octo-build` by module, schema digest,
  ordered request position/expression digest pairs, and all four limits;
  valid entries return the decoded canonical manifest without evaluation,
  while missing/corrupt/key-mismatched/schema-stale entries re-build and
  re-store. Stores validate manifests against the schema first, build
  failures are never cached, and failures render through
  `MetaCachedManifestError` (`Evaluation`/`Cache`).
- Canonical reflection schemas (D482): `ReflectionSchema::encode_canonical`/
  `decode_canonical` encode and strictly decode `octo-reflect-v1` records
  (module, ordered declarations with kind/visibility/type params/params/
  ret/ty/impl metadata/fields/variants/methods/attributes/spans) with empty
  strings encoding absent optional fields, enum spellings, and re-encode
  equality; failures render through `ReflectionSchemaDecodeError`
  (`Canonical`/`Structure`).
- Cached reflection schemas (D483): `store_reflection_schema_in` validates
  round-trip canonical encoding and writes
  `<root>/reflection-schemas/<digest>.octo-reflect`;
  `load_reflection_schema_from` rejects malformed digest arguments and treats
  missing, corrupt, or digest-mismatched entries as cache misses.
  `store_cached_reflection_schema`/`load_cached_reflection_schema` resolve
  the shared cache root through
  `OCTO_CACHE`/`OCTO_CACHE_DIR`/`XDG_CACHE_HOME`/`HOME` and return `None`
  when caching is disabled.
- Meta string predicate builtins (D484): `starts_with` and `ends_with`
  perform byte prefix/suffix matching over two `Str` operands and return
  `Bool`, keeping arity checked before arguments and deterministic
  `ArityMismatch`/`TypeMismatch` diagnostics; the `octo-meta-expr-v1`
  decoder accepts both builtin spellings.
- Meta string transform builtins (D486): `index_of` returns the byte offset
  of the first occurrence of a `Str` needle in a `Str` haystack or `-1` when
  absent (empty needle returns `0`), and `replace` performs non-overlapping
  left-to-right replacement of every occurrence of a non-empty `Str` pattern
  with a `Str` replacement (empty pattern returns the input unchanged),
  keeping arity checked before arguments and deterministic
  `ArityMismatch`/`TypeMismatch` diagnostics; D527 extends `replace` to a
  `List` operand with `from`/`to` values, replacing every structurally equal
  element in order after predicted `memory_cells` checking; the
  `octo-meta-expr-v1` decoder accepts both builtin spellings.
- Meta string split/join builtins (D488): `split` splits a `Str` on every
  occurrence of a non-empty `Str` separator returning `List[Str]` while
  preserving empty fields (empty separator returns a single-element list
  containing the input), and `join` joins a `List[Str]` with a `Str`
  separator returning `Str` (empty list returns `""`, non-`Str` elements are
  deterministic type errors); both keep arity checked before arguments and
  the `octo-meta-expr-v1` decoder accepts both spellings.
- Meta string normalization builtins (D490, D526): `trim` strips leading
  and trailing Unicode whitespace from a `Str` operand, `trim_start`/`trim_end`
  strip only leading or trailing Unicode whitespace, `to_lower` applies
  Unicode lowercase mapping, and `to_upper` applies Unicode uppercase
  mapping, all arity-one returning `Str` with arity checked before arguments
  and deterministic `ArityMismatch`/`TypeMismatch` diagnostics; the
  `octo-meta-expr-v1` decoder accepts all five spellings.
- Structured data-parallel map (D115): builtin
  `parallel_map(worker, count) -> List[Int]`, where `parallel_map` is a
  reserved top-level name and the first argument must be an unqualified
  visible top-level non-generic function with signature `(Int) -> Int`,
  written as `parallel_map(worker, count)`. D121 adds
  `parallel_map(worker, count, context)`, requiring a `(Int, Int) -> Int`
  worker that receives `(index, context)` with an immutable `Int` context
  passed by value to every invocation. For the context form `count` and
  `context` are evaluated once, left-to-right, before the range check. The
  `Int` count is evaluated once; `result[i] = worker(i[, context])` for
  `0 <= i < count` in index order. `count` must be in `0..=i64::MAX/8` or both
  native and interpreter trap with `ParallelCount` (`parallel_map count out of
  range`) at the call span; a worker trap aborts the process with the normal
  source-located message. Workers receive only the `Int` index (and optional
  context) and return one `Int` stored in a disjoint result slot: there is no
  shared mutable octo state, no captures, no `ref`/`mut ref` parameters, and
  no non-`Int` result transfer. Native
  execution may run workers concurrently on at most `min(count, 8)` pthreads;
  the interpreter executes them sequentially in ascending index order, and
  freestanding wasm32 executes the same sequential loop in generated IR (no
  threads/host imports). Worker `print` calls are serialized line-by-line by
  the runtime but their native order is scheduling-dependent and must not be
  assumed; results and traps are deterministic across paths. Proof-lite treats
  `parallel_map` as out of fragment (`unknown`); no new C/Rust ABI type is
  added (the result is an ordinary `List[Int]`).
- `print` is a builtin intrinsic, resolved by the checker and lowered to
  runtime calls. It takes exactly one `Int`, `Bool`, or `Str` argument and
  appends a trailing newline; `Bool` prints as `true`/`false` (D002, D009).
  `len` is a builtin intrinsic for `List[T]` and `Str`. They may move into a
  prelude layer later.

### 3.3 Memory model

- Scalars (`Int`, `Bool`, `None`) and fixed-width vectors
  (`Vector[T, N]`, D114) are `Copy`. `Str` and `List[T]` are always
  affine. A `struct` copies iff all fields copy; `enum`, `Option[T]`, and
  `Result[T, E]` copy iff all variant payload fields copy.
- `parallel_map` is the only concurrent execution construct (D115/D121):
  worker functions take an `Int` index (plus an optional immutable `Int`
  context value) and return an `Int` into a disjoint list slot,
  with no captured/shared mutable octo values; runtime allocation tracking
  and output/abort writes are synchronized so worker allocations, drops, and
  print lines are safe across threads. Language-level atomics, shared mutable
  state, and thread handles remain absent.
- Shareability/capture classification (D448): `crates/compiler/src/share.rs`
  centralizes the shared capture rules for future structured regions (C3.1)
  and second-class closures (C5.2) over `TypeDefs`. `ShareClass` has `Share`,
  `Move`, and `ExclusiveChunk`; `share_class(defs, ty)` returns `Share` for
  copy value types (`Int`, `Bool`, vectors, and copy aggregates) and `Move`
  for `Str`, `List`, affine/non-copy aggregates, unresolved generics/params,
  missing definitions, and the return-only `None`. `is_shareable(defs,
  is_ref, ty)` is false for `None`, true for an immutable `ref` capture of any
  value type, and otherwise true only for `Share`; mutable captures require an
  explicit disjoint indexed chunk (the reserved `ExclusiveChunk` class) and
  are not admitted by this predicate. D449 adds the shared `CaptureMode {
  Shared, Mutable, Move }` lattice (`join` strongest-wins ordered `Shared <
  Mutable < Move`) and `capture_mode(defs, ty, is_mut, by_value)`: mutating
  uses are `Mutable`, by-value captures of affine/owned types are `Move`, and
  copy values or immutable borrows are `Shared`; `None` has no capture mode.
  No syntax, pipeline, or backend behavior changes.
- Affine values move by default on assignment, passing by value, return,
  aggregate construction, and `match`. Reuse after a move is `E0006` with a
  suggested fix (`.clone()` or pass a reference). Reading an affine field or
  list element in a non-owning context (print/len/comparison) is a borrowed
  read; moving it out requires `.clone()` (`E0006`).
- `.clone()` is explicit deep copy for owners, allowed only on place
  expressions (variables, fields, list elements). `.clone()` on a local
  `List[Str]` copies the buffer and every owned element.
- References: `name: ref T` and `name: mut ref T` (with `mut` in the type
  annotation) are allowed on function parameters only. The call site passes a
  variable directly; the argument must be a local variable or another `ref`
  parameter. Borrows are call-scoped; conflicting borrows in one call and
  moves/assignments while borrowed are `E0006`. Assigning to an immutable
  `ref` is rejected; assigning to a `mut ref` stores through the reference
  and drops the previous value. `for x in xs` holds an immutable borrow of a
  local list for the loop body. No references escape calls, cannot be
  returned, and have no surface lifetime syntax (D012).
- Struct and enum methods (D037, D040) desugar to ordinary function calls
  with the receiver as the first argument (HIR name `Type.method`, LLVM symbol
  `@octo_fn_Type.method`); associated functions (D041) desugar to ordinary
  function calls with no receiver (`Type.name` / `@octo_fn_Type.name`) and
  use normal argument rules. Overloaded operators (D044) resolve to ordinary
  calls to the receiver type's `op_*` instance method (receiver first, then
  operand for binary operators); wrong arity or a non-Bool comparison result
  is `E0004`, and a missing method on a user type is `E0004` with the expected
  `def Type.op_name(...)` hint. Reverse operators (D045) resolve to the right
  operand type's `op_r*` method through HIR `ReverseCall`, which evaluates the
  left operand before the right receiver to preserve source order while the
  lowered call still passes receiver first; reverse Bool `op_rand`/`op_ror`
  with a `Bool` left parameter instead use HIR `ShortCircuitReverseCall`,
  lowering to an existing MIR branch and call so the receiver/call are skipped
  when the Bool left decides the result, and passing a copy or call-scoped
  reference according to the operand parameter mode (D084/D087); automatic
  `!=` wraps the `op_eq`
  or `op_req` call in HIR unary `not`. In-place compound operators (D046)
  resolve `target op= value` on a user type to an ordinary HIR expression
  call `Type.op_i*(ref target, value)` on local targets, so they reuse the
  same lowering and borrow rules with a `mut ref` receiver and a `None`
  return. Missing in-place methods fall back to an ordinary binary operator
  call stored into the local target through HIR `Stmt::Assign` (D047),
  reusing all binary-operator dispatch, validation, lowering, and drop
  behavior. For field/list-element place targets (D137), resolver emits HIR
  `Stmt::OperatorCompoundPlace` with target/value, resolved method/type
  args, and a forward/reverse in-place or binary shape; lowering evaluates
  the RHS argument first, lowers the target place once, passes a
  `CallArg::PlaceRef` for `ref`/`mut ref` target parameters (LLVM passes the
  computed place pointer; the interpreter uses a temporary slot with
  writeback for mutable references) or a copy temp for value target
  parameters, and for binary shapes stores the call result through
  `Stmt::AssignPlace`. Affine move-out through value target parameters,
  immutable-ref/borrowed/moved place roots, and vector-lane overload targets
  are rejected with `E0004`/`E0006`; built-in place compound keeps the D039
  `Stmt::CompoundAssign` path.
  Diagnostics, trace output, contracts,
  proof-lite, borrow checking, and drops are therefore shared with functions. A value
  receiver copies or moves like a normal argument; a `ref`/`mut ref` receiver
  takes a call-scoped borrow of a variable or another reference parameter,
  with the same `E0006` mutability rules. No runtime method table or dynamic
  dispatch exists.
- Place assignment (D038) targets field/list-element chains rooted in a local
  or reference parameter. The RHS is evaluated before target index
  expressions; the target's previous affine value is dropped before the new
  value is stored; copy places skip the drop. Storing an affine RHS moves it
  (clearing the source drop flag), and the root local/parameter drops the
  stored value at scope exit. Assigning through an immutable `ref`, while the
  root is borrowed, or after it was moved is `E0006`; non-place targets are
  `E0001`; type mismatches are `E0004`. List-element bounds traps keep the
  `[` span. Proof-lite treats place assignment as out of fragment.
- Compound assignment (D039) reads and writes the same local/place targets
  with the same root/mutability/move rules. It evaluates the RHS before
  target index expressions, evaluates target indices once, computes with the
  binary operator's trap rules (trap span is the compound operator), drops
  the old affine value after computing the new one, and then stores it; RHS
  operands are read non-moving. Proof-lite treats field/list-element compound
  assignment as out of fragment (`unknown`), while D048 models whole-local
  built-in compound assignment in the linear fragment and evaluates the RHS
  before reading the old local target so a mutating RHS call updates the
  target value the operation then reads (D174). For a user
  struct/enum target, D046 instead dispatches
  `op_iadd`/`op_isub`/`op_imul`/`op_idiv`/`op_imod` with `self: mut ref T`
  returning `None`, mutating the target in place; local and field/list-element
  place targets are accepted (D137), with the target place computed once and
  passed as a call-scoped `mut ref`, while vector-lane targets are rejected.
  If that method is missing, D047 tries forward/reverse binary operator
  dispatch for `x op y` and, when it returns `T`, assigns the result back to
  the local target through `Stmt::Assign` or to the place target through
  `Stmt::AssignPlace` using ordinary drop/move rules; a mismatched result
  type is `E0004`, and if neither method exists the missing diagnostic is
  `E0004` with `T.op_iadd`, `T.op_add`, and `x = x + value` hints.
  Proof-lite models user operator compound calls on field/list-element
  targets through the operator-method summaries for all four forward/reverse
  in-place/binary shapes, evaluating the RHS before target indices and
  writing the updated receiver or binary result back into the computed place
  path; literal-backed symbolic-index place reads reuse exact conditional
  literal selection (D250). Reverse in-place methods (D136) on a user RHS type call
  `Type.op_ir*(receiver, target)` with the receiver first and the target
  second as a call-scoped `mut ref`; they run after target-owned in-place/
  binary methods and before reverse binary fallback (and before D079 for
  non-user targets), accept local and field/list-element place targets
  (D137), and validate arity/target `mut ref`/`None` return at use sites.
  Trace shows the call and the method's assignment to its target parameter;
  proof-lite models forward/reverse in-place and binary operator calls on
  local and D137 place targets through operator-method summaries with place
  writeback (D250). HIR `OperatorCompoundPlace` carries
  `ForwardInPlace`/`ForwardBinary`/`ReverseInPlace`/`ReverseBinary` shapes
  for field/list-element targets (D137); monomorphization rewrites the target/
  value and instantiates the method with its argument order before lowering.
- Swap statements (D042) accept `place1, place2 = place2, place1` only.
  Targets are locals or D038 place chains with equal types; each place is
  evaluated once (left then right) and values exchange without drops or
  move-state changes, so affine values remain live in their new places.
  Immutable-ref, borrowed, and moved target roots are `E0006`; type
  mismatches are `E0004`; non-place targets and non-reversed forms are
  `E0001`. HIR `Stmt::Swap` lowers to one MIR `Stmt::Swap { left, right, ty }`;
  LLVM loads both places then stores them swapped, the interpreter exchanges
  shared slots and logs `swap <left> <-> <right>`; proof-lite exchanges
  whole-local modeled symbols and reports `unknown` for place-chain swaps
  while havocing both roots (D048).
- Parallel assignment (D043) accepts `p1, p2, ... = e1, e2, ...` on existing
  locals/places with one value per target; the exact reversed two-place form
  remains D042 `Swap`. All RHS expressions evaluate left-to-right into hidden
  temporaries, then target indices evaluate left-to-right, then stores run
  left-to-right through ordinary `Assign`/`AssignPlace` semantics (old affine
  targets drop before storing, affine RHS values move, whole-local targets
  become live again). HIR `Stmt::ParallelAssign` lowers to existing MIR
  statements with no new opcode; trace logs each target assignment in order.
  Proof-lite evaluates whole-local modeled parallel assignment against the
  pre-statement environment and stores left-to-right; field/list targets and
  out-of-fragment values report `unknown` and havoc all target roots (D049).
  A side-effect-free out-of-fragment RHS leaves only its own target unmodeled
  while modeled sibling targets keep their facts; a failed RHS that may mutate
  caller locals through `mut ref` calls still invalidates the statement and
  havocs all target roots (D251).
- No GC. Drop of owned values is deterministic at scope exit in reverse
  declaration order, including early `return`, `break`, and `continue`; match
  bindings drop at arm exit; moved-from locals do not drop again; value
  parameters drop at function exit; `ref` parameters are not dropped.
  Temporaries are hidden locals dropped with their enclosing scope unless
  moved out. Non-owning affine field/index reads (print/len/comparison) lower
  to unregistered view temporaries that never acquire drop ownership, so
  reusing those temporaries across loop iterations does not drop borrowed
  values (D322). There are no user-defined destructors in the prototype.
- `Str` is `{ ptr, len, owned }`; literals are static and non-owning, while
  concatenation and `.clone()` allocate through the runtime and are owned.
  `List[T]` owns a runtime-allocated buffer (including empty lists) and frees
  it on drop. Heap operations use `octo_alloc`/`octo_free`; the runtime
  counts live allocations and `octo_runtime_finish` aborts on a leak after a
  normal `main` return. Bounds checks on `List` indexing and overflow checks
  on `Int` arithmetic abort with source-located messages; a bounds trap's span
  is the `[` token (D012).

### 3.4 Contracts and proof-lite

- `requires` and `ensures` clauses appear at the top of a function body before
  executable statements. `result` names the return value in `ensures` and is
  available when the return type is `Int` or `Bool` (D014); referencing it in
  other functions is an `E0004` diagnostic. Loop `invariant` clauses appear at
  the top of a loop body before statements.
- Runtime enforcement (D015): `requires` checks run at function entry in
  source order; `ensures` checks run at every `return` and on implicit `None`
  fall-through before scope/parameter drops; `invariant` checks run at the
  start of each loop iteration; `assert` checks run in place. Failures abort
  with `<source>:<line>:<col>: runtime error:`, the clause text, and the
  function name (assert failures report the assertion expression). Native and
  interpreter paths share these messages.
- Proof-lite (D015) runs on typed HIR after borrow checking and reports the
  visible verdicts `proved`, `unknown`, or `failed` for `ensures` clauses;
  `requires` clauses are assumptions. The bounded fragment covers `Int`/`Bool`
  locals and parameters, literals, unary `-`/`not`, linear `+`/`-`,
  multiplication by a constant, division/modulo by constant `±1` (D066) or
  other non-zero constant divisors via linear quotient/remainder constraints
  with truncation-toward-zero sign rules (D077); constant-divisor `/` and `%`
  share quotient/remainder symbols per dividend and divisor, and when every
  dividend variable already has a shared pair for the same divisor (integer
  divisors with `2 <= |c| <= 64`, up to 16 terms) a bounded carry relation
  links the result remainder to the pair remainders so parity, divisibility,
  and quotient-sum obligations prove without unbounded search (D388),
  comparisons (including `Bool ==`/`!=`), `and`/`or`, and path conditions
  from `if`/`return`. `while`,
  range-`for`, and `for ... in list` loops are analyzed only with explicit
  invariants (entry and preservation obligations, invariant assumed at loop
  exit); nested loops need the inner invariant to carry facts that outer
  invariants rely on after inner-loop mutation, with missing inner facts,
  unestablished entry facts, and unproved preservation staying `unknown`
  (D414); the preservation havoc includes every local mutated by direct
  statements or by calls/operators with `mut ref` arguments in loop
  conditions, invariants, and bodies (D172); range-`for` models
  once-evaluated bounds and the hidden iteration counter (D051), and
  `for ... in list` models list lengths with an arbitrary fresh `Int`/`Bool`
  element per iteration (D052). Pure list literals retain
  modeled element symbols for constant-index reads (D057), and constant-index
  places update literal-backed lists (D058). Constant-index reads of
  parameter lists yield deterministic arbitrary element symbols (D061):
  scalar/string/enum-like elements (`Option`/`Result`/enum discriminants,
  D064) and struct/list elements use one unified path encoding (D075). A
  deterministic symbol is a base parameter-list element (constant index
  `< 4096`) plus up to four path steps, each a struct field or constant list
  index with index `< 256`, so mixed paths such as `xs[0].pairs[0].x`,
  `xs[0].deep[0][0]`, `List[List[Struct]]` fields, and four-step struct
  chains are modeled for reads and constant-index parameter-list places
  (writes, compound, swap/parallel, D063/D065/D069/D070/D072/D073/D075).
  Structural tuples (D208) use the same symbolic field/path representation for
  tuple parameters, literals, numeric fields, nested tuple/struct/list shapes,
  destructuring bindings, tuple return summaries, D207 tuple match tests/guards, D217 user match guards, and
  D211 structural tuple equality/inequality and D212 tuple ordering, while
  tuple elements outside the modeled fragment (such as vectors) keep dependent
  clauses honestly `unknown`; partial destructuring binds modeled targets and
  leaves only unmodeled bindings absent (D249).
  Modeled list/string lengths live in a tagged variable namespace with
  `len >= 0` enforced by the solver for parameter, fresh/havoc, and
  deterministic element/field lengths (D067/D068). On non-trapping
  executions, evaluating a constant-index read or write on a modeled list
  assumes `index + 1 <= len(list)` on the path (expression reads, place
  chains, branches, loops, `print` arguments, `assert`, and clause/invariant
  evaluation), with `and`/`or` right-operand bounds conditional on the left
  operand so short-circuited expressions add no assumption (D076); a decisive
  constant left operand skips proof evaluation of the right expression
  entirely, and a symbolic left operand whose right expression can mutate
  caller locals through `mut ref` calls stays out of fragment rather than
  applying side effects runtime may skip (D175). Proof-lite refreshes plain
  copy-local operands whose lowering read is deferred until after later
  sibling expressions run (binary operands, call/reverse/short-circuit call
  arguments, struct/enum literal fields, index bases, and place-assignment
  RHS values); every plain-local nested place-chain index step is refreshed
  from the post-evaluation environment after later index expressions run, so
  a later index expression mutating an earlier deferred plain-local index
  updates the read/write target instead of staying out of fragment (D176,
  D247). A struct/enum literal
  field expression that evaluates out of fragment while able to mutate caller
  locals through `mut ref` calls invalidates the modeled environment instead
  of retaining stale locals (D177). Contract clauses evaluate in order with
  their `mut ref` side effects: function analysis captures pre-call parameter
  values before `requires` and poisons the state when a failed `requires` or
  `ensures` clause may have skipped mutations; call-summary evaluation keeps
  pre-call arguments for effect/result instantiation while evaluating
  `requires` assumptions sequentially and rejecting failed mutating `requires`
  or `ensures` assumptions (D178). List literals evaluate items left to right
  with their side effects, refresh deferred plain copy-local items from the
  post-item environment, keep failed items that may mutate locals out of
  fragment, and still retain non-mutating unknown items and the literal length
  (D179); vector literals remain out of fragment. Discarded non-function
  expression statements (`print`, `len`, other calls/literals) evaluate
  modeled argument/operand side effects and gate failed expressions that may
  mutate locals out of fragment, while failed side-effect-free expressions
  preserve modeled locals (D180). When an index expression may mutate locals,
  proof-lite builds the full nested place chain with D176 deferred-index rules
  and reads the final place from the post-index environment, so unrelated
  mutations in nested bases verify while a nested earlier plain-local index
  mutated by a later index is refreshed to its post-mutation value (D181,
  D247). Constant-index
  writes on freshly modeled nested lists (arbitrary fresh-shape lengths that
  are neither parameter nor path identities) record exact element values and
  read them back, while unwritten indices, other symbolic keys, deeper
  uncached paths, and parameter-backed path-depth/index guards stay out of
  fragment (D182). Unwritten intermediate elements of those fresh-shape lists
  are synthesized from the element shape and tainted for counterexample
  purposes, so deeper constant-index writes and field/list updates remain
  exact while arbitrary parts stay `unknown` (D183). Constant-index reads of
  unwritten elements in freshly modeled nested lists use deterministic
  arbitrary element symbols keyed by the list length variable and index, so
  repeated reads alias and preserve write facts while tainted counterexamples
  remain `unknown` and distinct outer/inner keys stay independent (D187).
  Nested list templates stored inside `mut ref` symbolic-index effect
  templates carry callee-internal fresh-shape identities; template
  instantiation materializes those lists as fresh tainted caller identities
  while preserving their exact constant/symbolic writes, so nested writes such
  as `xs[i][0] = 5`, multi-key outer writes, and deeper nested writes transfer
  through summaries while mismatched, aliasable, or copy-valued nested
  postconditions stay `unknown` (D188). Compatible aliasable symbolic writes
  that store the same value (possibly aliasing keys agree) are tracked
  exactly, while conflicting values or later conflicting updates stay
  `unknown` (D191). In-place nested symbolic updates record the initial
  arbitrary element template per written key and pair it with the caller's
  current element on summary transfer, so untouched sibling fields and nested
  cells retain caller facts while whole-element replacements clear the pairing
  metadata and stay conservative (D192). Summary transfers that add a new
  symbolically written key propagate the paired caller element as the result
  template's initial element metadata, so pairing survives chained wrapper
  summaries while replacement chains stay conservative (D193). Constant-index
  and symbolic-index writes on the same list compose when every possibly
  aliasing entry stores the same value, so reads of exact constant-written
  slots and compatible mixed summary transfers stay exact while conflicting
  values or untracked constant reads stay `unknown` (D194). Write keys are
  also disjoint when equality of their linear indices is infeasible under
  the current proof context (requires assumptions, path, and statement
  bounds), so constrained constant/symbolic writes with differing values
  compose exactly while satisfiable-equal contexts stay conservative
  (D195). `mut ref` summary templates also validate and transfer with an
  optional proof context built from evaluable callee `requires` clauses plus
  caller argument/statement bounds, so path-disjoint defined effects transfer
  through summaries while satisfiable-alias effects stay conservative (D196).
  Statement calls additionally feed caller `requires` assumptions and the
  current path into summary compatibility, so disjoint earlier caller writes
  compose with summarized `mut ref` effects while unconstrained possible
  aliases stay conservative (D197). Expression and operator calls evaluate
  under the same caller context propagated through recursive expression
  evaluation and statement expression sites, so disjoint writes also compose
  for calls nested in assignments, conditions, loops, returns, and other
  expressions while unconstrained aliases stay conservative (D198).
  Variable `/`/`%` divisors with context-proven positive or negative signs
  gain sound sign and magnitude bounds for quotient and remainder, while
  unknown divisor signs stay out of fragment (D199). Non-linear multiplication
  of two symbolic integers gains sound sign and lower-bound facts when the
  proof context or syntactic square/negated-square structure establishes the
  operand sign relation, without asserting the nonlinear product equality;
  D222 canonicalizes product factors into sorted primitive linear factors with
  scalar scales so commutative, associative, constant-scaled, and negated
  forms share one opaque product variable, while unknown-sign products taint
  the variable so dependent counterexamples stay `unknown` (D200/D222). A
  variable divisor also returns exact quotient `0` and remainder
  dividend `x` when the context proves the divisor sign and `|x| < |d|`
  (D201). When the context proves `d != 0` and the dividend sign but not the
  divisor sign, remainder `%` still adds the dividend-sign bounds and
  `|r| <= |x|` (D202), and quotient `/` gains magnitude bounds `|q| <= |x|`
  (conditioned on the dividend sign when it is unknown) without inferring a
  divisor sign (D244); D246 also shares quotient/remainder symbols linked by
  the exact truncating identity `q * d + r == x` and adds remainder
  magnitude/sign bounds conditional on the dividend and divisor signs
  (`|r| <= |d| - 1`), keeping the nonlinear product tainted when its sign is
  not context-proven so dependent counterexamples stay `unknown`. A dividend proven
  zero by context bounds returns exact `0` for `/` and `%` whenever the
  divisor is context-proven nonzero, even with unknown divisor sign (D203).
  When the divisor sign and dividend sign are both context-proven,
  variable-divisor `/` and `%` share quotient/remainder symbols linked by the
  exact truncating identity `q * d + r == x` through the canonical nonlinear
  product monomial; when only the divisor sign is proven, conditional quotient
  and remainder sign/magnitude bounds and the same shared identity still
  model both signs of the dividend (D223/D224/D225); D246 extends the shared
  identity and conditional remainder bounds to context-proven nonzero
  unknown-sign divisors while keeping the unknown-sign product tainted so
  dependent counterexamples stay `unknown` (D223/D224/D225/D244/D246). Nested
  place-chain plain-local index steps are refreshed from the post-evaluation
  environment after later index expression side effects, so mutating an
  earlier deferred plain-local index updates the final place target (D247).
  Shape-changing nested literal-list symbolic writes use ragged union slots
  with conditional old/new length and leaf equalities (D248). Partial tuple
  destructuring binds modeled targets and leaves unmodeled bindings out of
  the environment without poisoning unrelated facts (D249). Place-target
  overloaded compound calls use operator-method summaries with place
  writeback, and literal-backed symbolic-index place reads use exact
  conditional literal selection (D250). Unmapped
  callee-internal leaf values
  in nested struct/list summary templates (such as unmodified sibling fields)
  materialize as fresh tainted caller symbols, so exact assigned struct fields
  transfer while dependent sibling facts and copy-valued field writes stay
  `unknown` (D189). Repeated internal leaf variables within one summary
  template share a per-instantiation synthetic caller symbol, so copied or
  expression-derived fields preserve their equalities while copies across
  distinct outer elements or keys remain `unknown` (D190). `mut ref` list
  summaries transfer multiple symbolic-index writes onto pristine
  parameter-backed caller lists when instantiated keys are distinct and
  disjoint by nonzero constants (or all constant) and onto literal caller
  lists when all instantiate to distinct in-range non-negative constants;
  mixed constant/symbolic keys, duplicate keys, incompatible aliasable keys,
  and non-pristine callers stay out of fragment (D184); compatible
  equal-value aliasable keys are tracked (D191). Symbolic
  indices, paths deeper than four steps, per-step indices `>= 256`, base
  indices `>= 4096`, out-of-range literal reads, and recursive/over-budget
  shapes stay out of fragment. `match` on modeled
  enum/`Option`/`Result` values executes a known variant's arm with modeled
  payload bindings, or splits unknown-variant matches into one path per arm
  with a discriminant equality condition and arbitrary modeled payload
  bindings (D054); repeated matches on the same enum value (same
  discriminant) reuse deterministic payload symbols keyed by discriminant,
  variant, and field index, so repeated bindings alias while unsupported
  payload types remain unmodeled (D145); out-of-fragment scrutinees yield
  `unknown`. Branch paths start from the function's `requires` assumptions,
  and an unknown-variant match runs only the arm of the unique variant that is
  positively feasible under the current path (otherwise it keeps the per-arm
  split), so contradictory or `requires`-disjoint branches refine correctly
  (D386). Concrete enum equality/inequality refines payload facts only for
  same-variant payload-exact comparisons; tag-only equality does not imply
  payload equality, arbitrary equality does not imply a variant tag, and
  opaque payload equality stays `unknown` (D386). Struct
  literals, field reads, and field-chain place
  assignment/compound/swap/parallel targets on modeled fields are modeled
  with field-symbol structs (D055/D056); out-of-fragment fields and places
  stay `unknown`; constant-index list-element places update literal-backed
  lists (D058), `.clone()` preserves a modeled value for reads and `match`
  scrutinees (D059), string values model byte length plus concatenation
  (`len`, `+`, `+=`, D060), `==`/`!=` is proved for literal-backed string
  contents (D062) and for unknown-content strings with the same structural
  content origin (parameters, fresh symbols, deterministic field/element
  leaves, copies/clones, empty-string concatenation, and structurally
  identical concatenations; D080, with concatenation origins flattened and
  adjacent literals merged so associativity and literal regrouping also
  preserve origins; D081). Unknown or different-origin string equality is
  modeled as equal byte lengths plus an opaque content predicate, so
  length-implied string inequalities prove, opaque content predicates are
  keyed by canonical origin pairs after canceling matching literal prefix/
  suffix characters and matching non-literal origin pieces from both sides
  so repeated and symmetric comparisons share one predicate and shared-
  literal or shared-origin boundaries cancel (D083/D088/D090), equality
  congruence/transitivity axioms over up to twelve enrolled atomic/literal
  core origins propagate chains and shared-literal equalities and subsume
  literal-conflict implications (D085/D086), compared equal-piece-count
  concatenation origins outside that closure use a forward component-wise
  congruence implication plus targeted transitivity over up to twelve tracked
  concatenation origins (mixed concat/atomic triples and all-concat triples;
  D092/D093); counterexample formulas propagate top-level boolean unit
  conjuncts to a fixed point before DNF expansion (D094); `failed`
  counterexamples that still depend on an opaque content predicate are
  conservatively reported `unknown`; comparisons with the empty literal reduce
  exactly to
  length equality because the empty string is the unique length-zero string
  (D089), cancellation that exposes an empty core also reduces to length
  equality (D091), and after cancellation origins with fixed leading or
  trailing literal characters that disagree are contradictory (`Const(false)`),
  so impossible concatenation equalities make the path unsatisfiable (D098);
  missing origins/out-of-fragment comparisons stay out
  of fragment
  (D062/D080/D081/D082/D083/D085/D086/D088/D089/D090/D091/D092/D093/D094/D098);
  when DNF expansion exceeds the cube cap, a bounded deterministic DPLL-style
  fallback branches on the smallest Boolean variable and recomputes DNF per
  branch, reporting `Sat`/`Unsat` only when the explored assignments decide
  the formula and `Unknown` at its depth/node limits (D099). A non-constant
  divisor `d` is modeled for `/` and `%` when the dividend is an exact linear
  constant multiple `k * d` (including `0` and the same linear expression),
  giving quotient `k` and remainder `0` on non-trapping paths where `d` is
  nonzero; when the current proof context proves a variable divisor strictly
  positive or negative, truncating `/` and `%` add sign and magnitude bounds
  derived from the proven operand signs (`|q| <= |x|`, remainder sign follows
  the dividend, `|r| <= min(|x|, |d| - 1)`) without asserting the nonlinear
  quotient/remainder identity (D199); single-variable constant equalities
  implied by `requires`, an `if`/`else` branch, or an `assert` substitute that
  constant into later
  environment expressions and path conditions (D140), and linear equalities
  refine the first variable whose coefficient exactly divides every remaining
  coefficient and the constant to the negated rest divided by that
  coefficient, updating later pending replacements for chained equalities
  (D185/D186). A symbolic read of a
  modeled parameter-backed list with an element shape adds the non-trapping
  bounds `0 <= index` and `index + 1 <= len(list)` to the path and uses a
  deterministic arbitrary element symbol keyed by list identity and index
  expression, so repeated identical reads alias; a counterexample that depends
  on such an arbitrary element is reported `unknown` rather than `failed`
  (D141). A symbolic list-element write on a pristine modeled parameter-backed
  list (no constant or other symbolic writes) or an update of the same
  already-tracked symbolic key adds the same non-trapping bounds and is read
  back exactly for the same `(list, index)` key; a new symbolic key is also
  tracked when its linear index differs from every already-tracked key by a
  nonzero constant, so disjoint constant-offset writes such as `xs[i]` and
  `xs[i + 1]` compose exactly (D173); a possibly aliasing new key is also
  tracked when every possibly aliasing existing key stores the same value,
  and an exact-key overwrite is allowed unless another possibly aliasing key
  stores a conflicting value (D191); a constant write and a symbolic write may
  coexist when every possibly aliasing entry stores the same value, and
  differing values are allowed when the current proof context proves the
  linear keys can never be equal (D194/D195). Conflicting aliasable keys update
  every possibly aliasing symbolic or constant entry to a fresh piecewise
  symbol constrained `key == new_index => new_value` and
  `key != new_index => old_value`; constant reads select the matching symbolic
  value or deterministic base element, and symbolic reads relate tracked
  non-disjoint entries conditionally while partitioned lists are rejected from
  function summary export so bound facts are never dropped across calls
  (D398). Conditional equality also covers shape-backed nested/parameter-backed
  lists: equal shapes relate lengths under the condition and relate every
  constant slot written on either side through its exact write or
  deterministic/cached base element, so nested conflicting outer keys over
  inner constant slots and struct-field lists partition at arbitrary shape
  depth (D400); inner lists with symbolic writes, havoc, or partitions stay
  out of conditional equality, and unwritten nested slots remain arbitrary.
  Compatible mixed summary transfers remain exact, while incompatible
  parameter-backed nested list element shapes stay out of fragment; symbolic
  reads at unrelated keys use fresh arbitrary tainted elements whose
  counterexamples stay `unknown` (D142). For a call to a same-program function
  whose parameters are value, immutable `ref`, or `mut ref` parameters and
  whose `ensures` clauses are proved in a monotone summary fixpoint, proof-lite
  models the call result as an arbitrary tainted value and
  assumes those proved `ensures` clauses at the call site with the callee's
  parameters mapped to the evaluated argument symbols and `result` mapped to
  the fresh result symbol (D143); for source builds this same-program summary
  eligibility applies across loaded module boundaries (only proved `ensures`
  are assumed, cyclic dependencies stay `unknown`, and interfaces carry no
  proof-summary section yet; D411); a counterexample depending on an arbitrary
  result is reported `unknown`, never `failed`. When every explicit return
  path yields the same modelable expression over parameters/literals, that
  return template is instantiated against the caller arguments (including
  nested calls, identity scalars/structs/enums/lists, and literal/list-alias
  results) as an exact untainted value, so genuine failures report `failed`
  (D167). When explicit returns disagree, D233 captures branching return cases
  only if every return state is modeled and each path condition and return
  expression is strictly parameter-derived, adding `path_i => result ==
  value_i` facts at call sites (covering branching pure helpers such as
  prelude `min`/`max`/`abs`); D258 materializes a caller result shape from a
  compatible literal union of the case values so literal list/aggregate slots
  receive conditional equalities (including ragged branch lengths); D235
  resolves condition paths over struct fields
  and literal parameter paths through the same parameter mappings as the
  template, so conditions may compare fields of any parameter; D236 maps
  enum/Option/Result discriminant conditions to caller discriminants (or known
  variant constants) and adds the exhaustive disjunction of case conditions at
  call sites; D237 maps interned opaque string-content equality predicates in
  branch conditions through caller string origins (including concatenation),
  so string-equality branches over `Str` parameters prove for literal,
  `requires`-guarded, and caller-path predicates while unconstrained content
  mismatches stay `unknown`; D238 maps the same opaque predicate origins
  through struct-field and list-element path substitutions, covering `Str`
  fields and list elements in conditions while unmapped origins stay `unknown`;
  D239 maps direct enum-parameter payload symbols in branch-summary conditions
  and templates to caller literal payloads or deterministic caller payload
  symbols keyed by discriminant, variant, and field index, so payload-extracting
  helpers and payload-guarded effects prove for known/opaque enum arguments,
  while summary conditions retain unrefined branch guards instead of exporting
  simplified equality refinements; D240 extends payload mapping through the
  existing mapped enum symbols for struct fields, literal list elements, and
  tuple elements, while symbolic-index list matches stay `unknown`. Branching
  returns with opaque/non-marshallable conditions or internal/tainted values
  keep the fresh tainted arbitrary result and dependent counterexamples stay
  `unknown`. When summarized `mut ref`
  final values differ across modeled return paths, D234 captures branching
  effect cases only if every state is modeled and each path condition and
  final value template is strictly parameter-derived, instantiating conditional
  `condition_i => final == value_i` facts (and literal list shape when the
  first case is a literal list) at call sites; D235 resolves condition paths
  over fields of any parameter and literal parameter elements through the same
  parameter mappings as the template, D236 maps enum/Option/Result discriminant
  conditions and records the exhaustive case-condition disjunction at call
  sites, D237 maps interned opaque string-content equality predicates through
  caller string origins, D238 maps those predicates through struct-field and
  list-element path substitutions, D239 maps direct enum-parameter payload
  symbols to caller payloads, keeps exported summary conditions unrefined,
  and extends payload mapping through mapped nested enum paths (struct/tuple
  fields and literal list elements), while opaque non-string conditions,
  tainted or internal templates, and unsupported final shapes keep the D168
  fallback.
  When a summarized call's `mut ref` effect is unknown or cannot be
  instantiated (opaque-condition branching mutation, fresh-result assignment,
  or an uninstantiable template), the affected caller argument is conservatively
  havoced to a fresh tainted value instead of discarding the statement: callee
  `requires` remain assumed on non-trapping paths, post-call `ensures` are
  skipped when any effect was havocked, and clauses independent of the
  mutated value (tautologies, unaffected locals) can prove while any
  counterexample depending on the havoc stays `unknown` (D168). Havocked lists
  allocate deterministic path bases from a bounded range disjoint from
  parameter-list and struct-parameter offsets, so constant-index reads/writes
  survive loop and call-effect havoc; elements read from a tainted havoc base
  and summary effects/results derived from tainted arguments are tainted so
  dependent counterexamples still report `unknown` (D169). Ordinary reverse
  operator calls evaluate the left operand before the receiver while mapping
  callee parameters in receiver-first order and reuse call-summary exact/
  tainted results and `mut ref` effects (D170). Short-circuit forward and
  reverse boolean operator calls evaluate operands in source order, return a
  decisive constant Bool without the method call (skipping receiver evaluation
  in reverse form), and otherwise summarize contract-free, `mut ref`-free
  operator methods by combining the Bool operand with the method result; operator
  methods with contracts, `mut ref` parameters, missing summaries, or
  side-effecting receivers in reverse form remain out of fragment (D171).
  Return-`None`
  functions can also carry
  summaries, and a function-call expression statement handled by a proved
  summary preserves the caller's symbolic state while assuming only proved
  `ensures` clauses that do not mention the discarded result; clauses
  mentioning `result` are skipped so the ignored result cannot taint later
  proofs (D144). All same-program functions with value/`ref`/`mut ref`
  parameters and a modeled or `None` return shape are summarized, including
  clause-free functions; clauses without proved `ensures` contribute no
  postcondition assumptions, and callee `requires` clauses are assumed at
  call sites on non-trapping paths (D146/D147/D148). For `mut ref` parameters,
  summaries track a per-parameter effect: unchanged parameters are preserved
  and scalar `Int`/`Bool` parameters or struct/enum values with modeled
  straight-line `Int`/`Bool` field templates over callee parameter locals and
  initial scalar fields are transferred to the caller local by statement calls
  and by direct assignment/return expression calls, with post-call `ensures`
  evaluated under the transferred state; unchanged non-scalar subfields pass
  through structurally, static string/list literal templates transfer, and
  the symbolic environment is threaded mutably through expression evaluation
  so nested, condition, and call-argument mutating calls write back
  left-to-right; parameter-backed list constant-index element writes compose
  into caller list writes/items (including length-derived values and literal
  callers), and a single exact symbolic-index write composes onto pristine
  parameter-backed caller lists (including updating the same already-tracked
  symbolic key), and parameter-backed string effects compose string lengths
  and structural origins for `mut ref Str` parameters and struct string fields
  (including concatenation with literals and other string parameters), and
  string parameters concatenations compose into list element writes, list
  literal resets, and known enum payload templates, and list value
  replacements (another list parameter or a list with a changed modeled length)
  instantiate as fresh lists carrying the substituted length, element
  identity, and modeled writes, and derived nested list/field path symbols
  rooted at a parameter-backed list substitute against the paired caller list
  path so nested element writes compose, path-tagged string origin atoms
  substitute through the same nested path mapping for nested string copies,
  and struct parameters carry deterministic disjoint field paths so
  struct-field list elements read/write locally and through summaries, and
  template paths/origins rooted at mapped struct-field list bases substitute
  through the mapped caller path (covering same-field element copies and
  string-element copies), and caller literal lists (top-level parameters and
  struct fields) resolve template path leaves, container identities, and
  Bool/Str/Int path symbols through their literal elements/fields (including
  nested literal lists/structs and string/Bool elements) while preserving
  unchanged literal elements, and value/immutable-`ref`-parameter struct
  fields resolve template paths against the caller argument struct (symbolic or literal)
  including nested fields and modeled list fields/elements, and literal
  value-list parameter elements/fields and container copies resolve through
  their modeled literal items (including struct/string/nested-list elements),
  and a single symbolic-index write whose instantiated index is a constant
  non-negative value transfers as a constant write onto literal or
  parameter-backed lists (including nested targets), and enum values copied
  from enum parameters, struct enum fields, or list-enum elements transfer to
  caller enum positions preserving the caller discriminant and payload
  identity (D236 captures parameter-derived enum/Option/Result discriminant
  branch cases, while other enum-dependent branching effects remain unknown), while
  constant-write plus symbolic composition,
  symbolic writes/reads onto literal callers or conflicting keys,
  initial-element-dependent writes from unmapped bases, out-of-range literal
  element paths, unmapped string-origin effects, branching/unknown effects
  beyond the D168 tainted-havoc fallback and D234/D235/D236/D237/D238/D239/D240/D241/D242/D243/D244/D245/D246/D247/D248/D249/D250/D251/D252/D253/D254/D255/D256/D257/D258 parameter-derived
  cases, and unmodeled return shapes or call
  arguments stay out of fragment
  (D148/D149/D150/D151/D152/D153/D154/D155/D156/D157/D158/D159/D160/D161/D162/D163/D164/D165/D166/D167/D168/D169/D170/D171/D172/D173/D174/D175/D176/D177/D178/D179/D180/D181/D182/D183/D184/D185/D186/D187/D188/D189/D190/D191/D192/D193/D233/D234/D235/D236/D237/D238/D239/D240/D241/D242/D243/D244/D245/D246/D247/D248/D249/D250/D251/D252/D253/D254/D255/D256/D257/D258). Functions with unmodeled return shapes, unmodeled call arguments,
  recursive/cyclic summary dependencies, and out-of-fragment calls stay out of
  fragment. Loops without invariants, unmodeled calls,
  unknown-sign nonlinear multiplication beyond D200/D222 sign, lower-bound, and canonical monomial identities,
  unknown-sign or zero `/`/`%` divisors (D066/D077/D140/D199), unknown-content
  string
  equality beyond
  D082/D086/D088/D089/D090/D091/D092/D093/D094
  length/origin/congruence/cancellation/empty-literal reasoning, unmodeled
  symbolic list places/writes (incompatible nested literal-list symbolic
  writes or alias-changing write states), conflicting nested-list literal
  shapes, out-of-bounds ragged writes, lists larger than the 128-item
  selection cap or literal alternatives over the 256-node selection budget,
  and paths outside the D075 path bounds (or unmodeled out-of-range indices)
  are out of fragment and yield `unknown`, while small invariant
  `Int`/`Bool`/string/struct/tuple/known-enum literal-backed lists and
  recursively uniform or ragged literal-backed nested-list shapes (including
  nested enum elements via D241 conditional discriminant/payload transfer,
  ragged widest-union results with conditional length and slot equations via
  D242, and payload-free opaque enum variants related by conditional
  discriminants while un-cached payload access stays unknown via D243, and
  fixed-lane vector aggregate leaves including nested list/struct/enum
  compositions via D410) select
  exactly through conditional element and leaf field equations for symbolic
  indices (D226/D227/D228/D229/D230/D242/D243/D410, bounded per-list cap 128
  and total literal-node budget 256 since D396), and direct symbolic-index writes
  (including nested-list known-variant enum writes) into
  literal-backed lists, including nested place paths, rebuild fixed slots with
  conditional old/new equations so later constant and symbolic reads see exact
  updated values (D231/D232), with shape-changing replacements represented by
  ragged union slots sharing conditional length and leaf equalities (D248);
  DNF cubes are normalized and stronger subsumed
  cubes are pruned so repeated conditional facts from chained nested
  symbolic-index writes stay within the deterministic cube cap (D245);
  conflicting symbolic/constant keys update aliasing entries as piecewise
  conditional symbols over scalar/string/struct/enum/literal-list/vector
  leaves while partitioned lists stay out of summary export (D398), and
  shape-backed nested lists relate lengths and tracked constant slots
  conditionally for nested conflict partitions (D400), with
  cross-literal string content equality that
  remains on the opaque-content boundary reported `unknown`; obligations
  beyond
  the solver's expansion/node limits or needing
  reasoning beyond single-row integer cuts also stay `unknown` (D077/D078).
  The solver is in-tree
  and deterministic (exact rational Fourier–Motzkin elimination plus
  branch-and-bound integer search with `i64` variable bounds, checked `i128`
  arithmetic, and expansion/node limits that return `unknown`). During
  elimination each inequality is scaled to primitive integer coefficients by
  the lcm of coefficient denominators and the gcd of the integer
  coefficients, with the right-hand side divided by the gcd and floored;
  because every modeled variable is an integer this preserves the integer
  solution set while pruning the rational relaxation, and identical
  coefficient rows keep only the tightest right-hand side (D078). The solver
  eliminates variables in deterministic ascending id order and reconstructs
  a rational model by back-substitution. Every clause report carries internal
  provenance (the contributing proof rules and deterministic unknown/budget
  causes) for diagnostics and tests, while the user-facing report format is
  unchanged (D139). Unknown clauses additionally expose deterministic,
  deduplicated prover-idiom hints from those causes through
  `ClauseProvenance::hints()`/`ClauseReport::hints()`; proved and failed
  clauses have no hints, and legality evidence appends ` hints=...` only for
  unknown clauses (D387). Every accepted obligation also mints a zero-search
  witness over the exact counterexample formula (unit-propagation
  contradiction, structural DNF certificate with per-step infeasible-prune
  certificates, certified linear-combination or integer-split infeasibility
  for each final cube, or a Boolean branch tree) and replays it before
  reporting `proved`; replay performs only syntactic normalization/subsumption
  and checked arithmetic, never solver search, and a mint or replay failure
  fails closed to `unknown` (D414). Budgets and solver caps are deterministic;
  an exhausted cap or an unknown/infeasible solver branch combination stays
  `unknown` rather than being reported as a proof.
- `Int` arithmetic is modeled as mathematical integers. `proved` means the
  clause cannot evaluate to false on any non-trapping execution in the
  fragment; overflow traps remain separately enforced. `failed` means the
  solver found a satisfying counterexample model to the obligation under the
  path and `requires` assumptions.
- Runtime contract checks stay in the binary by default: proof verdicts never
  strip or alter lowered checks. The explicit `--strip-checks <proved|all>`
  switch (D032, on `build`/`run`/`emit`) can remove checks: `proved` removes
  only `ensures` checks whose proof-lite verdict is `proved` (matched by
  function and clause span) and consumes only the opaque verifier-minted
  `ProvedCheckFacts` token minted by proof-lite, while `all` removes every
  lowered contract/invariant/assert `Check`; arithmetic-overflow,
  list-bounds, and leak traps always remain, and interpreter paths stay fully
  checked (D401). The switch is never silent: it prints
  `note: --strip-checks=<mode> removed <N> runtime check(s)` to stderr even
  when `N` is 0.

### 3.5 Rust interop boundary

- **Direction and ABI:** two explicit ABI modes exist in both directions
  (D016, D021, D026).
  - **C ABI (stable recipe):** Rust exposes `#[unsafe(no_mangle)] pub extern
    "C"` wrappers; octo uses `extern "C":` and `export "C" def ...`.
  - **Native Rust ABI (pinned profile):** Rust exposes plain
    `#[unsafe(no_mangle)] pub fn` items (the Rust calling convention, no
    `#[repr(C)]` shim); octo uses `extern "Rust":` and `export "Rust" def
    ...`. Rust's native ABI is not a stable cross-compiler ABI, so this mode is
    pinned to the measured profile `rust-1.96.0-x86_64-unknown-linux-gnu`
    (rustc 1.96.0, x86-64 Linux). It is not claimed stable across rustc
    versions or targets; the C ABI remains the stable boundary and the only
    path for owned `Str` returns.
  No unwinding, exceptions, callbacks, or threads cross either boundary. Rust
  panics must abort (`panic = "abort"`), matching octo's no-unwinding model.
- **Octo -> Rust surface syntax:** top-level `extern "C":` / `extern
  "Rust":` blocks declare bodyless functions (`def rs_add(a: Int, b: Int) ->
  Int`). The symbol name is the declaration name verbatim; `main` and
  `octo_`-prefixed symbols are rejected. `E0009` covers unsupported ABIs
  (only `"C"` and `"Rust"` are accepted) and ABI-incompatible parameter/return
  types (D017, D026).
- **Rust -> octo surface syntax:** top-level `export "C" def name(params) ->
  Type:` and `export "Rust" def name(params) -> Type:` declare a normal octo
  function plus an ABI wrapper using the function name as the symbol (D021,
  D026). `main` and `octo_`-prefixed export names are rejected with `E0009`,
  as are reference parameters and non-ABI types; native Rust export names that
  are Rust keywords are also rejected. Export-only files receive a synthetic
  empty `main` for checking/executable mode; library artifacts omit `@main`.
- **Value mapping (D017, D021, D036, D095, D097, D100, D101, D102, D103, D104):** `Int` <-> `int64_t` / LLVM `i64`,
  `Bool` <-> C `bool` with `zeroext i1`, `None` return <-> `void`.
  - `Str` parameter in either direction is a borrowed `{ptr, len}` view
    (`%T.CStr`); the caller keeps ownership and the view is valid only for the
    call. In octo->Rust the octo owner is not moved; in Rust->octo the
    wrapper builds a non-owned octo `Str` so octo never frees the host's
    buffer.
  - `Str` return in either direction is caller-owned. An octo->Rust bridge
    must allocate it through `octo_alloc`; octo converts it to `%T.Str` with
    `owned = true` and releases it with `octo_free`. A Rust->octo wrapper
    returns an owned octo buffer directly and clones a non-owned one (for
    example a literal) with `octo_str_clone`; the Rust host must release every
    returned buffer with `octo_free` and may call `octo_runtime_finish` after
    freeing all returns to check for octo leaks.
  - Native SysV C-ABI argument placement is shared by LLVM and owned x86-64
    through the planner in `abi.rs` (D393): `Int`/`Bool` use one GP slot and
    `Str`, `List`, scalar/16-byte option/result/enum/tuple/struct values use
    two; arguments that do not fit the six GP slots (`rdi`–`r9`, with a hidden
    `sret` pointer consuming slot 0) move to the stack in argument order, and
    a two-slot value never splits across registers and stack. Memory
    aggregates (24+ bytes) always cross on the stack and do not consume GP
    slots. LLVM emits stack-placed aggregates as `byval` copies (matching
    Clang's C ABI lowering), while owned x86-64 reads and writes inline stack
    words; outgoing stack areas are 16-byte aligned and signatures whose
    stack bytes exceed the signed 32-bit displacement remain rejected. The
    pinned native Rust ABI profile stays six-slot and does not use this
    planner.
  - `List[T]` over `Int`, `Bool`, `Str`, fixed-width scalar vectors
    `Vector[Int|Bool, N]` (`1..=16`, D415), scalar structural tuples with
    at least two `Int`/`Bool`, fixed-width scalar vector, scalar user
    struct, or scalar-payload user enum elements
    (D349/D350/D417/D445/D446/D447), scalar-payload `Option`/`Result`
    (D321), scalar-payload user enums with `Int`/`Bool`, nested scalar user
    struct, scalar structural tuple, fixed-width scalar vector, or
    scalar-payload user enum fields per variant flattened to one C word per
    scalar leaf (D343/D418/D436/D447),
    scalar-user-enum-payload `Option`/`Result` values
    over those scalar user enums (standalone D357/D419
    and `List[Option[E]]`/`List[Result[E1, E2]]` rows D358/D419; widened rows
    described below), scalar-vector-payload `Option`/`Result` values and
    `List[Option[Vector[...]]]`/`List[Result[Vector[...], Vector[...]]]` rows
    over `Vector[Int|Bool, N]` with `N` in `1..=16` (D421; widened rows
    described below), struct- and tuple-payload `Option`/`Result` values over
    any scalar struct field count or any recursively nested scalar tuple
    with at least two `Int`/`Bool`/nested-scalar-tuple fields at every level
    (standalone D351/D355/D420/D423 and
    `List[Option[...]]`/`List[Result[...]]` rows D352/D356/D420/D423; widened
    rows described below),
    direct nested scalar `Option[Option[Int]]`/`Option[Option[Bool]]`
    (D328/D363–D365), affine `Option[Str]`/`Result[Str, Str]` and
    direct nested affine `Str` option chains of depths two through
    sixty-three (D368–D371, D422), `Result[Option[Str], Option[Str]]`/
    `Result[Option[Str], Str]`/`Result[Str, Option[Str]]` (D372/D373), and
    `Option[Result[Option[Str], Option[Str]]]`/
    `Option[Result[Option[Str], Str]]`/`Option[Result[Str, Option[Str]]]`
    (D374), and nested enum-shaped `Option`/`Result` compositions over
    direct `Str`/`Option[Str]` sides and depth-two-through-sixty-three
    affine `Str` option chains such as
    `Option[Option[Result[Str, Str]]]`, `Option[Option[Result[Int, Str]]]`,
    `Option[Option[Result[Option[Str], Str]]]`,
    `Option[Result[Option[Str], Int]]`, and
    `Option[Result[Result[Int, Str], Result[Int, Str]]]` (D452), plus
    `Option[Result[Option[Option[Str]], Str]]`,
    `Result[Option[Option[Str]], Option[Option[Str]]]`,
    `Option[Option[Result[Option[Option[Option[Str]]], Int]]]`,
    `Result[Shape, Str]`, `Result[Rec, Str]`, `Result[Str, Rec]`, and
    `Result[Vector[Int, 4], Str]` (D453), plus `Option[List[T]]` composite
    sides over C-ABI-safe list elements such as
    `Result[Option[List[Int]], Str]`, `Option[Result[Option[List[Int]], Str]]`,
    `Result[Option[Str], Option[List[Int]]]`, and
    `Result[Option[List[Str]], Option[List[Str]]]` (D455), plus
    bare `List[T]` composite sides over C-ABI-safe list elements such
    as `Result[List[Int], Str]`, `Result[List[Str], List[Int]]`,
    `Option[Result[List[Int], Str]]`, `Result[Option[Str], List[Int]]`,
    and `Option[Result[List[Str], Option[List[Int]]]]` (D456)
    at any element or nested leaf position
    (D323/D325/D368–D374, D452, D453, D455, D456),
    `Option[List[...]]` elements (D326), and
    recursively nested lists over those elements (D036/D095/D097, C ABI only)
    maps to `%T.CList = { ptr, i64 }`, emitted only when used.
    `Option[List[T]]` composes with the same element set (D324/D325/D328),
    including immediate and nested affine enum list elements
    (`Option[List[Option[Str]]]`, `Option[List[List[Option[Str]]]]`), and
    when used as a list element maps to a 24-byte `%T.COptionList` row with
    tag normalization and recursive payload conversion (D326). Direct nested
    scalar options `Option[Option[Int]]`/`Option[Option[Bool]]` are supported
    as signatures and 24-byte `%T.COptionOption` list rows (D327/D328),
    scalar option chains of depth two through sixty-three over `Int`/`Bool`
    leaves as signatures and `8*(depth+1)`-byte
    `%T.COptionOption... = { i64, %T.COption... }` list rows with dynamically
    emitted named types (D363–D365, D422: depth three is 32-byte
    `%T.COptionOptionOption`, depth four is 40-byte
    `%T.COptionOptionOptionOption`, depth five is 48-byte
    `%T.COptionOptionOptionOptionOption`, and so on through depth sixty-three);
    nested options deeper than sixty-three levels and affine direct nested
    `Str` options deeper than depth sixty-three (D368–D371, D422) remain
    unsupported.
    The same recursive list
    conversions apply to freestanding wasm32 C exports (32-bit pointers,
    flattened/sret aggregates), including affine enum leaves,
    `Option[List[...]]` elements (D323–D326), scalar- and affine-payload
    user-enum list rows, standalone scalar- and affine-payload user-enum
    values (D343–D348, D418 for multi-field scalar user enums), enum-payload
    `Option`/`Result` values and rows over multi-field scalar user enums
    (D419) and affine-payload user enums (D429), struct- and tuple-payload
    `Option`/`Result` values and rows over
    any scalar struct field count or scalar tuple arity and recursively
    nested scalar tuples (D420/D423), standalone
    fixed-width scalar vectors and their list
    rows (D415), vector-payload `Option`/`Result` values and their list rows
    over scalar vectors (D421), and scalar structural tuples with `Int`/`Bool`,
    fixed-width scalar vector, scalar user struct, or scalar-payload user enum
    elements (at least two
    elements) as standalone values or list elements (D349/D350, D417, D445,
    D446, D447; two-element
    tuples keep the legacy standalone `Option`/`Result`
    payloads (D351) and D352 rows while wider tuples use widened D420 rows),
    standalone and list-element scalar
    user structs with any non-empty count of `Int`/`Bool` fields (D353,
    D354, D416), standalone and list-element affine user structs with
    `Int`/`Bool`/`Str`, nested scalar user struct, scalar structural tuple,
    fixed-width scalar vector, affine structural tuple, nested affine user
    struct, or nested affine-payload user enum fields and at least one `Str`
    leaf (D426/D438/D440/D442), their
    `Option`/`Result` values, list rows, and `Option[List[...]]`
    compositions (D427: `%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>`
    rows of `1 + max(affine C words)` after the leading normalized tag with
    active-side `Str` transfer/clone and inactive/absent words zeroed; D430
    extends those struct-payload `Result` rows to mixed plain `Int`/`Bool`
    and scalar/affine user-struct sides),
    affine structural tuples with at least two elements, at least one `Str`
    leaf recursively, each element `Int`/`Bool`/`Str`, a scalar user struct
    (D435 profile), a fixed-width scalar vector (D415 profile), a scalar
    structural tuple (D417/D423 profile), a nested affine structural tuple, an
    affine user struct (D440 profile), or an affine-payload user enum (D441
    profile), as standalone values, list elements, and `Option`/`Result`
    payload values and list rows (D428/D439/D443: `%T.CTupleAffine<W>` rows of
    `Int`/`Bool leaves + 2 * Str leaves` words with nested scalar aggregate
    elements contributing their flattened scalar leaf count and nested affine
    user struct or affine-payload user enum elements contributing their full
    recursive C row words, and widened
    `%T.COptionTuple_A<W>`/`%T.CResultTuple_<OkTag>_<ErrTag>` rows with shared
    SysV memory placement and active-side `Str` transfer/clone),
    one- or
    two-field scalar user structs keeping the legacy
    standalone `Option[S]`/`Result[S1, S2]` C-ABI payloads
    (D355: 24-byte `%T.COptionStruct`/`%T.CResultStruct` aggregates with tag
    and struct-word normalization and zeroed inactive payloads), wide scalar
    user structs as `Option[S]`/`Result[S1, S2]` payloads with
    `%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>` rows of
    `1 + max(struct C words)` `i64` words (D420: normalized outer tag,
    normalized active-side `%T.CStruct_<Name>` words, zeroed inactive and
    short-side words), and those struct-payload `Option`/`Result` values as
    C-ABI list rows (D356: `List[Option[S]]`/`List[Result[S1, S2]]`, nested
    lists, and `Option[List[...]]` compositions with fixed 24-byte C rows for
    narrow payloads, widened rows for wide scalar structs (D420), and
    matching stride-aware internal rows), and standalone `Option[E]`/`Result[E1, E2]`
    payloads of scalar-payload user enums (D357: 24-byte
    `%T.COptionEnum`/`%T.CResultEnum` aggregates for zero-/one-field payloads
    with outer/inner tag and `Bool` normalization and zeroed inactive `None`
    payloads; D419 widens payloads over multi-field scalar user enums to
    `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows of
    `1 + max(payload C words)` `i64` words with the active payload's full
    `%T.CEnum`/`%T.CEnum_<Name>` row words, normalized outer/inner tags and
    `Bool` fields, and zeroed inactive/short-side words), and those
    enum-payload `Option`/`Result` values as C-ABI list rows (D358:
    `List[Option[E]]`/`List[Result[E1, E2]]`, nested lists, and
    `Option[List[...]]` compositions with fixed 24-byte C rows for narrow
    payloads, widened rows for multi-field scalar user enums (D419), and
    matching stride-aware internal rows), and affine-payload user enum
    `Option`/`Result` values and list rows (D429/D431: the enum's flattened
    `%T.CEnumAffine`/`%T.CEnumAffine_<Name>` C row contributes its tag plus
    per-field words (`Int`/`Bool` one word, `Str` two) to widened
    `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows of
    `1 + max(payload C words)` with mixed scalar/affine-enum and plain
    `Int`/`Bool` `Result` sides, guarded active-side `Str` transfer/clone,
    and zeroed inactive/short-side words; D432 admits arbitrarily nested
    `Option`/`Result` compositions whose leaves are plain `Int`/`Bool`,
    scalar-payload user enums, or affine-payload user enums, with recursive
    per-side widths, recursively tagged named rows, recursive owned
    conversion, and list rows of the same shapes; D433 extends those nested
    compositions to leaves that are scalar/affine user structs or scalar/
    affine structural tuples, such as `Option[Option[Aff]]`,
    `Result[Option[Small], (Int, Bool)]`,
    `Result[Option[(Int, Str)], (Bool, Int)]`, and
    `Option[Result[Option[Small], Option[Aff]]]`, D434 extends those
    nested compositions to fixed-width scalar vector leaves such as
    `Option[Option[Vector[Int, 4]]]`,
    `Result[Option[Vector[Bool, 1]], (Int, Bool)]`,
    `Option[Result[Vector[Int, 4], Vector[Bool, 2]]]`, and
    `Result[Option[Vector[Int, 4]], (Int, Str)]`; D452 extends those nested
    compositions to direct `Str` and `Option[Str]` sides such as
    `Option[Option[Result[Str, Str]]]`, `Option[Option[Result[Int, Str]]]`,
    `Option[Option[Result[Option[Str], Str]]]`,
    `Option[Result[Option[Str], Int]]`, and
    `Option[Result[Result[Int, Str], Result[Int, Str]]]`, and D453 lifts the
    dedicated-class restriction so any safe composite-side pair forms a
    generic `EnumResult` row with per-side widths, padding each side row to
    the wider side and normalizing nested option tags and inactive words
    while `StrResult`/`MixedStrResult`/`OptionStrResult` keep precedence when
    a shape matches those dedicated classes; D455 extends those nested
    compositions to `Option[List[T]]` composite sides with two-word C-list
    payloads such as `Result[Option[List[Int]], Str]`,
    `Option[Result[Option[List[Int]], Str]]`,
    `Result[Option[Str], Option[List[Int]]]`, and
    `Result[Option[List[Str]], Option[List[Str]]]`, including `List[...]`
    rows, with recursive affine-side detection and `%T.CList` emission;
    D456 admits bare `List[T]` composite sides over C-ABI-safe list
    elements such as `Result[List[Int], Str]`,
    `Result[List[Str], List[Int]]`, `Option[Result[List[Int], Str]]`,
    `Result[Option[Str], List[Int]]`, and
    `Option[Result[List[Str], Option[List[Int]]]]` with the same
    two-word C-list payload semantics), and
    standalone mixed scalar/`Str` `Result`
    values (D359: `Result[Int|Bool, Str]` and `Result[Str, Int|Bool]` as
    24-byte `%T.CResultMixed` aggregates with normalized tags and zeroed
    inactive payload words), and those mixed scalar/`Str` `Result` values as
    C-ABI list rows (D360: `List[Result[Int|Bool, Str]]` and
    `List[Result[Str, Int|Bool]]`, recursively nested lists, and
    `Option[List[...]]` compositions with fixed 24-byte `%T.CResultMixed`
    rows and stride-aware internal enum rows), and standalone enum-shaped
    `Option`/`Result` values over built-in scalar `Option`/`Result` payloads
    (D361: `Option[Result[...]]`, `Result[Option[...], ...]`, and
    `Result[Result[...], ...]` over `Int`/`Bool` scalar payloads sharing the
    D357 24-byte aggregates with centered outer/inner normalization), and
    standalone and list-row mixed plain `Int`/`Bool` and enum-shaped scalar
    `Result` values (D424: `%T.CResultEnum_<OkTag>_<ErrTag>` widened rows
    with two-word plain `{value, 0}` side rows and existing enum-shaped side
    conversion, normalization, and zeroing; D425 extends those rows to nested
    safe enum-shaped scalar `Option`/`Result` compositions such as
    `Result[Option[Option[Int]], Int]`, `Option[Result[Option[Int], Int]]`,
    `Option[Result[Option[Option[Int]], Int]]`, and nested scalar `Result`
    sides, with recursive per-side widths and recursively tagged named rows;
    D432 extends those nested compositions to leaves that are plain `Int`/`Bool`,
    scalar-payload user enums, or affine-payload user enums such as
    `Option[Option[E]]`, `Option[Result[E, Int]]`, `Result[Option[E], E2]`, and
    `Result[Option[Unit], Option[Unit]]`; D433 extends those nested compositions
    to scalar/affine user structs and structural tuples such as
    `Option[Option[Aff]]`, `Result[Option[Small], (Int, Bool)]`,
    `Result[Option[(Int, Str)], (Bool, Int)]`, and
    `Option[Result[Option[Small], Option[Aff]]]`; D434 extends those nested
    compositions to fixed-width scalar vector leaves such as
    `Option[Option[Vector[Int, 4]]]`,
    `Result[Option[Vector[Bool, 1]], (Int, Bool)]`,
    `Option[Result[Vector[Int, 4], Vector[Bool, 2]]]`, and
    `Result[Option[Vector[Int, 4]], (Int, Str)]`; D452 extends those nested
    compositions to direct `Str` and `Option[Str]` sides (for example
    `Option[Option[Result[Str, Str]]]` and
    `Option[Option[Result[Option[Str], Str]]]`) with canonical nested `Str`
    rows and option-tag normalization, and D453 broadens those compositions
    to direct `Str` sides in generic `Result` pairs and nested affine `Str`
    option-chain sides of depths two through sixty-three, including
    `Option[Result[Option[Option[Str]], Str]]`,
    `Result[Option[Option[Str]], Option[Option[Str]]]`,
    `Option[Option[Result[Option[Option[Option[Str]]], Int]]]`,
    `Result[Shape, Str]`, `Result[Rec, Str]`, and
    `Result[Vector[Int, 4], Str]`), and
    C-ABI list rows of those built-in enum-shaped `Option`/`Result` payloads
    (D362: `List[Option[Result[...]]]`, `List[Result[Option[...], ...]]`,
    `List[Result[Result[...], ...]]`, and combinations with user-enum
    payloads, recursively nested lists, and `Option[List[...]]` compositions
    with fixed 24-byte C rows and stride-aware internal enum rows), and
    standalone `Option`/`Result` over mixed scalar/`Str` results
    (`Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]`) and
    their `List[Option[...]]` rows via 32-byte `%T.COptionMixedResult = { i64,
    %T.CResultMixed }` values and stride-aware 40-byte internal enum rows
    (D366), and standalone `Option[Result[Str, Str]]` values and their
    `List[Option[Result[Str, Str]]]` rows via 32-byte
    `%T.COptionStrResult = { i64, %T.CResultStr }` values and stride-aware
    40-byte internal enum rows (D367), and standalone `Option[Option[Str]]`
    values and their `List[Option[Option[Str]]]` rows via 32-byte
    `%T.COptionOptionStr = { i64, %T.COptionStr }` values and stride-aware
    40-byte internal enum rows (D368), and standalone
    `Option[Option[Option[Str]]]` values and their
    `List[Option[Option[Option[Str]]]]` rows via 40-byte
    `%T.COptionOptionOptionStr = { i64, %T.COptionOptionStr }` values and
    stride-aware 48-byte internal enum rows (D369), and standalone
    `Option[Option[Option[Option[Str]]]]` values and their
    `List[Option[Option[Option[Option[Str]]]]]` rows via 48-byte
    `%T.COptionOptionOptionOptionStr = { i64, %T.COptionOptionOptionStr }`
    values and stride-aware 56-byte internal enum rows (D370), generalized by
    D371 to affine direct nested `Str` option chains of depths two through
    sixty-three (D422 raises the bound from thirty-one) with dynamically
    emitted `%T.COption...Str = { i64, prev }` aggregates (`8*(depth+2)`
    bytes), depth-generic recursive conversion delegating down to the D101
    `Option[Str]` conversion, stride-aware `8*(depth+3)`-byte internal enum
    rows, and depth-sixty-four rejection, extended by D372 to standalone
    `Result[Option[Str], Option[Str]]` values and their
    `List[Result[Option[Str], Option[Str]]]` rows (including nested lists and
    `Option[List[...]]` compositions) via 32-byte
    `%T.CResultOptionStr = { i64, %T.COptionStr }` values and stride-aware
    40-byte internal enum rows, and by D373 to the asymmetric
    `Result[Option[Str], Str]`/`Result[Str, Option[Str]]` values and rows
    (same aggregate and row layouts, with plain `Str` sides ignoring any
    incoming option tag, emitting canonical option tag `0`, and owning the
    active buffer), and by D374 to the outer-option
    `Option[Result[Option[Str], Option[Str]]]`,
    `Option[Result[Option[Str], Str]]`, and
    `Option[Result[Str, Option[Str]]]` values and rows via a 40-byte
    `%T.COptionOptionStrResult = { i64, %T.CResultOptionStr }` aggregate and
    stride-aware 48-byte internal enum rows (outer tag `0`=`Some`/non-zero
    normalized `1`=`None`; `None` zeroes the inner result without transfer or
    clone and `Some` delegates to the D372/D373 conversion). `Int`
    elements are
    contiguous `i64`/`int64_t`; `Bool` elements are one byte each (`0`/`1`,
    LLVM `i1` in memory, Rust `u8`/C `_Bool`). Parameters and returns
    **transfer ownership** (matching octo's move semantics): an octo->Rust
    list argument moves the local and the bridge must release the buffer with
    `octo_free`; a bridge-returned list must be allocated with `octo_alloc`
    and octo frees it. A Rust->octo `export "C"` list parameter is taken
    into an owning octo list and freed by octo at scope exit (the host
    allocates non-empty buffers with `octo_alloc` and transfers ownership;
    empty lists may be `{null, 0}`); exported list returns are caller-owned
    and freed by the host with `octo_free`. The same wrappers apply to
    freestanding wasm32 C exports (flattened `(ptr, len)` params, 16-byte sret
    returns; JS hosts use the exported `octo_alloc`/`octo_free`).
  - `List[Str]` (D095) uses the same `%T.CList` container whose element array
    holds `%T.CStr { ptr, i64 }` entries. Ownership of the element array and of
    every string buffer transfers with the list: an octo->Rust argument moves
    the local, transfers owned string buffers, clones non-owned elements (for
    example literals or borrowed `Str` parameters) with `octo_str_clone`, and
    releases the internal `%T.Str` element array; a bridge-returned list must
    allocate the element array and each string buffer (empty strings included)
    with `octo_alloc`, and octo moves them into owning `%T.Str` elements
    while releasing the C element array; a Rust->octo `export "C"` parameter
    takes each CStr buffer into an owned octo element and releases the
    incoming C element array, so octo frees every string and the internal
    array at scope exit; exported returns are caller-owned, so the host frees
    every string buffer and the element array with `octo_free`. Empty input
    lists may be `{null, 0}`; wrappers allocate zero-size buffers through
    `octo_alloc`. On wasm32 the same layout applies with 32-bit pointers and
    `i64` lengths (16-byte CStr element stride).
  - Nested `List[List[...]]` levels (D097) use `%T.CList` elements in the outer
    element array, converted recursively: scalar-list buffers are transferred
    directly, `List[Str]` elements use the CStr conversion above, and nested
    list elements convert each inner `%T.CList` before the replaced outer
    internal array is freed (octo->Rust) or each incoming `%T.CList` is moved
    into an internal list before the incoming outer C array is freed
    (Rust->octo). Ownership transfers recursively—every element array and
    every string buffer is owned by the callee on transfer—so hosts release
    each nested array and string buffer with `octo_free`. Conversion loops
    use SSA `phi` indices and never allocate stack per call.
  - Scalar `Option[Int]` and `Option[Bool]` (D100, C ABI only) map to
    `%T.COption = type { i64, i64 }`, emitted only when used. Tag `0` is `Some`
    and tag `1` is `None`; the payload slot is `i64` (`Option[Int]`) or
    zero-extended `0`/`1` (`Option[Bool]`), and `0` for `None`. Scalar
    options are copy values, so both directions convert by extracting/inserting
    the internal option tag and payload without allocation or ownership
    transfer; non-zero incoming tags normalize to `None`. D321 maps scalar
    options as 16-byte `%T.COption` list rows; D323 maps `Option[Str]` as an
    immediate 24-byte `%T.COptionStr` list row (tag `0`/non-zero normalized,
    `CStr` pair, ownership transferred); D325 nests those affine enum leaves
    through recursive scalar/affine list levels. D327 maps direct nested
    scalar options `Option[Option[Int]]`/`Option[Option[Bool]]` as 24-byte
    `%T.COptionOption = type { i64, %T.COption }` values (outer tag, inner
    `%T.COption`, zeroing the inner option and payload on `None`, normalizing
    non-zero tags and `Bool` payloads, with no allocation or ownership
    transfer). Native SysV passes/returns the 24-byte aggregate through
    hidden `sret`/`byval` memory pointers (counted against the five-GP limit
    with `sret`); wasm32 uses a 24-byte sret out buffer plus three flattened
    `i64` arguments (outer tag, inner tag, payload). D328 maps direct nested
    scalar options as 24-byte `%T.COptionOption` list rows (outer tag, inner
    tag, payload) with the same normalization rules on LLVM, owned x86-64,
    and wasm32; both backends convert rows in place with no allocation or
    ownership transfer. D363 extends the same mapping to depth-three scalar
    options `Option[Option[Option[Int]]]`/`Option[Option[Option[Bool]]]` as
    32-byte `%T.COptionOptionOption = type { i64, %T.COptionOption }` values
    (outer, middle, and inner tags plus payload; each `None` zeroes all later
    tags/payload and non-zero tags and `Bool` payloads normalize in both
    directions). Native SysV passes/returns the 32-byte aggregate through
    hidden `sret`/`byval` memory pointers; wasm32 uses a 32-byte sret out
    buffer plus four flattened `i64` arguments (outer tag, middle tag, inner
    tag, payload). Depth-three scalar options also map as 32-byte
    `%T.COptionOptionOption` list rows on LLVM, owned x86-64, and wasm32 with
    the same in-place normalization. D364 extends the same mapping to
    depth-four scalar options
    `Option[Option[Option[Option[Int]]]]`/
    `Option[Option[Option[Option[Bool]]]]` as 40-byte
    `%T.COptionOptionOptionOption = type { i64, %T.COptionOptionOption }`
    values and list rows with the same recursive normalization; native SysV
    passes/returns the 40-byte aggregate through hidden `sret`/`byval` memory
    pointers, wasm32 uses a 40-byte sret out buffer plus five flattened `i64`
    arguments (four tags and payload), and owned x86-64 returns wide internal
    values through a hidden sret buffer with 40-byte stack staging and list
    strides. D365 removes the fixed depth-four cap: direct scalar option chains
    of depth `2..=63` over `Int`/`Bool` are accepted as values and list rows
    (D422 raises the shared bound from 31; owned scratch is
    dynamically sized since D379), with named LLVM types generated recursively
    (`%T.COptionOption...` = `{ i64, <%T.COption...> }`, size
    `8*(depth+1)` bytes), recursive tag/payload normalization, wasm32 sret
    buffers plus `depth+1` flattened `i64` arguments, and owned x86-64
    dynamically sized wrapper frames, staging blocks, hidden-sret buffers, and
    list-row strides. Depth sixty-four or deeper remains rejected. D329 aligns owned x86-64 `Bool` payload normalization
    with LLVM's non-zero-to-true rule (`icmp ne 0`): scalar and nested scalar
    `Option`/`Result` `Bool` payloads and their list rows normalize any
    non-zero value to `1`/true in both directions (`test`/`setne` on owned),
    while direct scalar `Bool` and `List[Bool]` element byte/qword
    conversions keep low-bit `i1` semantics. The same wrappers apply
    to wasm32 C exports (two flattened `i64` parameters, 16-byte sret return
    for single-level scalar options).
  - Affine `Option[Str]` (D101, C ABI only) maps to
    `%T.COptionStr = type { i64, %T.CStr }`, emitted only when used. Tag `0`
    is `Some` with a `%T.CStr { ptr, i64 }` payload and tag `1` is `None`.
    Ownership transfers in both directions: an octo->Rust argument moves the
    local, transfers an owned string buffer, or clones a non-owned string
    (literal/borrowed parameter) with `octo_str_clone`, and the bridge frees
    the buffer; a bridge-returned `Some` buffer becomes an owning octo
    string and `None` normalizes to `{null, 0}`; a Rust->octo export
    parameter transfers its buffer to octo (freed at scope exit) and an
    exported `Some` return is caller-owned, with non-owned strings cloned.
    Native SysV uses hidden `sret`/`byval` pointer parameters for the 24-byte
    aggregate; wasm32 uses flattened `(tag i64, ptr i32, len i64)` parameters
    and a 24-byte sret return with the CStr at offset 8.
  - Affine `Option[List[T]]` (D102, C ABI only) maps to
    `%T.COptionList = type { i64, %T.CList }`, emitted only when used. Tag `0`
    is `Some` with a `%T.CList` payload and tag `1` is `None`. `T` must be a
    list element type (`Int`/`Bool`/`Str`, scalar or affine
    `Option`/`Result` such as `Option[Str]`/`Result[Str, Str]` at any nested
    leaf position (D321/D323/D324/D325), or recursively nested lists over
    those elements). Ownership transfers
    recursively through the list conversion in both directions: a
    octo->Rust argument moves the local and transfers/clones list buffers;
    a bridge-returned `Some` list moves into an owning octo list; a
    Rust->octo export parameter takes ownership; exported returns are
    caller-owned; `None` normalizes to a null list. Native SysV uses
    `sret`/`byval` for this 24-byte aggregate; wasm32 uses flattened
    `(tag i64, ptr i32, len i64)` parameters and a 24-byte sret return with
    the CList at offset 8.
  - Scalar `Result[ok, err]` (D103, C ABI only) maps to
    `%T.CResult = type { i64, i64 }`, emitted only when used, when both
    payloads are `Int` or `Bool`. Tag `0` is `Ok` and tag `1` is `Err`; the
    payload slot holds the active variant's `i64` or zero-extended `Bool`
    (`0`/`1`). Results with scalar payloads are copy values, so both
    directions convert by extracting/inserting the internal result tag and
    payloads without allocation or ownership transfer; non-zero incoming tags
    normalize to `Err` and `Bool` payloads normalize to `i1` (non-zero-to-true,
    D103/D329). D321 maps scalar
    results as 16-byte `%T.CResult` list rows; D361 additionally admits
    `Option[Result[Int|Bool, Int|Bool]]` as a standalone enum-shaped
    aggregate and D362 admits built-in enum-shaped `Option`/`Result` payloads
    as list rows (see below), while other nested result shapes remain
    rejected.
    Native SysV passes/returns the 16-byte aggregate
    directly; wasm32 uses flattened `(tag i64, payload i64)` parameters and a
    16-byte sret return.
  - Affine `Result[Str, Str]` (D104, C ABI only) maps to
    `%T.CResultStr = type { i64, %T.CStr }`, emitted only when used. Tag `0`
    is `Ok` with a `%T.CStr { ptr, i64 }` payload and tag `1` is `Err`.
    Ownership follows the D101 string-option model in both directions: a
    octo->Rust argument moves the local, transfers an owned buffer, or
    clones a non-owned string with `octo_str_clone`; a bridge-returned
    active buffer becomes an owning octo string and the inactive payload
    normalizes to an empty non-owned string; a Rust->octo export parameter
    transfers its buffer to octo; exported returns are caller-owned with
    non-owned strings cloned. Native SysV uses hidden `sret`/`byval` pointer
    parameters for the 24-byte aggregate; wasm32 uses flattened
    `(tag i64, ptr i32, len i64)` parameters and a 24-byte sret return with
    the CStr at offset 8. D323 maps `Result[Str, Str]` as an immediate 24-byte
    `%T.CResultStr` list row (active string always owns/transfers; non-zero
    tags normalize to Err); D325 nests those affine enum leaves through
    recursive scalar/affine list levels.
  - Scalar-payload user enums (D343/D344/D418/D436, C ABI only) are mapped as list
    elements (`List[E]`, recursively nested `List[List[E]]`, and composed with
    scalar `Option[List[...]]` and other existing list element types) and as
    standalone parameters and returns (D344). An eligible user enum has at
    least one variant and every variant has zero or more fields, each `Int`,
    `Bool`, a nested scalar user struct, a scalar structural tuple, or a
    fixed-width scalar vector (D418/D436; the field types compose recursively
    like scalar struct fields), with no flattened-leaf limit. Each value maps to a row with
    tag equal to the variant index; zero- and one-field scalar enums use the
    16-byte `%T.CEnum = type { i64, i64 }` row (unit variants store zero),
    while multi-field scalar enums use a named
    `%T.CEnum_<Name> = type { i64, ... }` row of `(1 + max_fields).max(2)`
    `i64` words, where `max_fields` is the widest variant's flattened scalar
    leaf count and leaf `k` (fields flattened depth-first) sits at word
    `1 + k` (D436); nested scalar struct/tuple/vector field rows are emitted
    by the recursing collectors. Active `Int` leaves copy, active `Bool`
    leaves (including nested scalar field leaves) normalize non-zero to true
    (`icmp ne 0` on LLVM, `test`/`setne` on owned) in both directions,
    inactive leaf words are zeroed, and
    out-of-range incoming tags normalize to the last variant. Scalar
    user-enum values are copy values, so conversion allocates no string or
    payload storage and ownership transfers only with an enclosing list
    buffer. Parameters and returns both convert the row; named enum rows are
    emitted only when a C-ABI signature, declaration, or list row uses them.
    Native SysV placement is owned by the shared `abi.rs` helpers: zero- and
    one-field scalar enums use two GP slots, while multi-field scalar enums
    are memory-passed (`(1 + max_fields) * 8` bytes with `byval` parameter and
    hidden `sret` return); wasm32 flattens standalone multi-field enum values
    to an out-pointer plus one `i64` per C row word and uses the named rows
    for list rows. D357 also maps standalone `Option[E]`/`Result[E1, E2]`
    C-ABI parameters and returns whose payload enums satisfy the scalar
    profile to 24-byte `%T.COptionEnum`/`%T.CResultEnum = type { i64, i64,
    i64 }` aggregates emitted only when used for zero-/one-field payload
    enums: field 0 is the normalized outer tag (`0` `Some`/`Ok`, non-zero
    normalized to `1`), field 1 is the active inner enum variant tag
    normalized to the last variant when out of range, and field 2 is the
    active inner `Int` payload or non-zero-to-true `Bool` payload; an
    inactive `Option` `None` zeroes fields 1 and 2 in both directions. D419
    extends the payload profile to scalar user enums with any number of
    `Int`/`Bool` fields per variant: zero-/one-field payloads keep the
    legacy 24-byte rows, while wider payloads use
    `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err> = type { i64, ... }`
    rows of `1 + max(payload C words)` `i64` words where word 0 is the
    normalized outer tag, payload word `k` is word `k` of the active inner
    enum's `%T.CEnum`/`%T.CEnum_<Name>` C row, inactive `None` rows and
    short/inactive `Result` sides zero remaining words, and inner tags and
    `Bool` fields normalize exactly as standalone enums; D436 extends this to
    scalar user enums with nested scalar aggregate variant fields using the
    same flattened `max_fields` leaf counts and recursive field conversion.
    Internal enum layout is unchanged. Native SysV passes and returns these rows through memory
    (`byval`/hidden-`sret`, sized from the defs-aware `abi.rs` helpers), while
    wasm32 uses an out-pointer plus one flattened `i64` JS argument per C row
    word. D358 also maps these enum-payload `Option`/`Result` values as C-ABI
    list elements (`List[Option[E]]`/`List[Result[E1, E2]]`, recursively
    nested lists, and `Option[List[...]]` compositions): narrow C rows are
    fixed 24-byte values, wide rows (D419) have per-shape width, while
    internal owned rows use the enum layout stride (16 bytes when both payload
    enums are unit-only, 24 bytes otherwise), so conversion is stride-aware
    and normalizes outer/inner tags and `Bool` payloads and zeroes inactive
    `None`/short-side words in both directions. D361 generalizes the standalone D357 payload predicate from
    scalar-payload user enums to any scalar enum-shaped payload: a
    scalar-payload user enum, a scalar `Option[Int|Bool]` (`%T.COption`), or
    a scalar `Result[Int|Bool, Int|Bool]` (`%T.CResult`). Thus
    `Option[Result[Int|Bool, Int|Bool]]`,
    `Result[Option[Int|Bool], ...]`, and
    `Result[Result[Int|Bool, Int|Bool], ...]` reuse the same 24-byte
    `%T.COptionEnum`/`%T.CResultEnum` aggregates with normalized outer/inner
    tags, normalized `Bool` payloads, and zeroed inactive `Option` `None`
    inner words, delegating the inner two-word aggregate conversion to the
    existing scalar `Option`/`Result` paths. Both `Result` sides must be
    enum-shaped (user enum or built-in scalar `Option`/`Result`). D424
    admits `Result` values and list rows that mix a plain `Int`/`Bool` side
    with an enum-shaped scalar side: the plain side occupies a conceptual
    two-word `{value, 0}` side row (`Bool` normalized non-zero-to-true,
    padding zeroed), narrow both-enum-shaped pairs keep the 24-byte
    `%T.CResultEnum` row, and widened pairs use
    `%T.CResultEnum_<OkTag>_<ErrTag>` rows sized
    `1 + max(payload C words)` with tags `Int`, `Bool`, enum name, `Option`,
    or `Result` (plain/plain `Result[Int|Bool, Int|Bool]` keeps `%T.CResult`
    and plain `Option[Int|Bool]` keeps `%T.COption`). D425 additionally
    admits recursively nested safe enum-shaped scalar `Option`/`Result`
    compositions as `Result` sides and standalone/list rows, for example
    `Result[Option[Option[Int]], Int]`,
    `Option[Result[Option[Int], Int]]`,
    `Result[Option[Option[Int]], Option[Option[Bool]]]`,
    `Option[Option[Result[Int, Bool]]]`, and nested scalar `Result` sides.
    A safe nested side is a plain `Int`/`Bool`, an `Option` chain of depth
    `1..=MAX_NESTED_OPTION_CHAIN_DEPTH` over those or over a safe nested
    scalar `Result`, or a safe nested scalar `Result` of those; user enums are
    excluded from nested composite sides, pure scalar option chains keep their
    `ScalarOption`/`NestedScalarOption` mapping (depth 64 and deeper stay
    rejected), and non-scalar sides stay rejected. Row widths recurse as
    `1 + inner words` for general `Option` sides and `1 + max(ok, err)` for
    general `Result` sides, while named row tags recurse as
    `Option_<inner>` for nested option chains and `Result_<ok>_<err>` for
    `Result` sides. Standalone `Option[Option[Int|Bool]]` keeps its separate
    D327 `%T.COptionOption` mapping, and depth-three and deeper pure scalar
    options keep the D363–D365 dynamically named `%T.COption...` mappings.
    D362 also maps these built-in-payload
    `Option`/`Result` values as C-ABI list rows
    (`List[Option[Result[...]]]`, `List[Result[Option[...], ...]]`,
    `List[Result[Result[...], ...]]`, combinations with user-enum payloads,
    recursively nested lists, and `Option[List[...]]` compositions) with
    fixed 24-byte C rows and stride-aware internal enum rows (24 bytes for a
    two-qword scalar payload, 16 bytes for unit-only user-enum payloads).
  - Standalone mixed scalar/`Str` `Result` (D359, C ABI only) maps
    `Result[Int|Bool, Str]` and `Result[Str, Int|Bool]` to
    `%T.CResultMixed = type { i64, i64, i64 }`, emitted only when used. Field
    0 is the normalized tag (`0` `Ok`, non-zero normalized to `1` `Err`); an
    active scalar side stores its `Int` or non-zero-to-true `Bool` in field 1
    and zeroes field 2; an active `Str` side stores `(ptr, len)` in fields 1
    and 2, transferring an owned buffer or cloning a borrowed literal with
    `octo_str_clone` on octo->Rust returns and taking ownership of the
    incoming buffer on Rust->octo parameters, where an inactive `Str` side
    becomes a deterministic empty non-owned string and an inactive scalar
    becomes `0`/`false`. Conversions are tag-branching so the inactive `Str`
    side is never transferred or cloned. Native SysV passes/returns the
    24-byte aggregate through `byval`/hidden `sret`; wasm32 uses flattened
    `(tag, word0, word1)` JS arguments with a 24-byte sret return. D360
    additionally admits these mixed scalar/`Str` `Result` values as C-ABI list
    elements (`List[Result[Int|Bool, Str]]`/`List[Result[Str, Int|Bool]]`,
    recursively nested lists, and `Option[List[...]]` compositions): C rows
    are fixed 24-byte `%T.CResultMixed` values while internal owned rows use
    the 32-byte enum layout (`{tag, ptr, len, owned}` on the `Str` side), so
    conversion is stride-aware, normalizes tags and `Bool` payloads, transfers
    or clones the active string, and zeroes inactive scalar words and empty
    non-owned inactive strings in both directions. D366 additionally admits
    standalone `Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]`
    values and their `List[Option[Result[...]]]` rows (including recursively
    nested lists and `Option[List[...]]` compositions) as 32-byte
    `%T.COptionMixedResult = type { i64, %T.CResultMixed }` C values with
    outer-tag normalization: `None` zeroes the whole inner mixed result without
    transferring or cloning a string, and `Some` delegates to the D359
    conversion; internal owned rows use a 40-byte five-qword layout
    (`outer tag, inner tag, word0, word1, owned flag`), native SysV passes and
    returns 32-byte values through `byval`/hidden `sret`, and wasm32 uses a
    32-byte sret out buffer plus four flattened `i64` arguments (outer tag,
    inner tag, word0, word1). D367 additionally admits standalone
    `Option[Result[Str, Str]]` values and their `List[Option[Result[Str, Str]]]`
    rows (including recursively nested lists and `Option[List[...]]`
    compositions) as 32-byte `%T.COptionStrResult = type { i64, %T.CResultStr }`
    C values: the outer tag normalizes `0`=`Some`/non-zero=`None`, `None`
    zeroes the entire inner `Result[Str, Str]` without transferring or cloning
    a string, and `Some` delegates to the D104 str-result conversion
    (normalized inner tag, active string transfer/clone, zeroed inactive
    payload); internal owned rows use the same 40-byte five-qword layout
    (`outer tag, inner tag, ptr, len, owned flag`) as D366, native SysV passes
    and returns 32-byte values through `byval`/hidden `sret`, and wasm32 uses a
    32-byte sret out buffer plus flattened fields (outer tag, inner tag, 32-bit
    pointer, length). D368 additionally admits standalone `Option[Option[Str]]`
    values and their `List[Option[Option[Str]]]` rows (including recursively
    nested lists and `Option[List[...]]` compositions) as 32-byte
    `%T.COptionOptionStr = type { i64, %T.COptionStr }` C values: the outer tag
    normalizes `0`=`Some`/non-zero=`None`, outer `None` zeroes the inner
    `Option[Str]` aggregate without transferring or cloning a string, and
    outer `Some` delegates to the D101 `Option[Str]` conversion (normalized
    inner tag, active string transfer/clone, zeroed inactive payload); internal
    owned rows use the same 40-byte five-qword layout (`outer tag, inner tag,
    ptr, len, owned flag`) as D366/D367, native SysV passes and returns 32-byte
    values through `byval`/hidden `sret`, and wasm32 uses a 32-byte sret out
    buffer plus flattened fields (outer tag, inner tag, 32-bit pointer,
    length). D369 additionally admits standalone
    `Option[Option[Option[Str]]]` values and their
    `List[Option[Option[Option[Str]]]]` rows (including recursively nested
    lists and `Option[List[...]]` compositions) as 40-byte
    `%T.COptionOptionOptionStr = type { i64, %T.COptionOptionStr }` C values:
    every tag normalizes `0`=`Some`/non-zero=`None`, outer or mid `None`
    zeroes the inner `Option` aggregates without transferring or cloning a
    string, and outer `Some` delegates to the D368 depth-two conversion
    (normalized mid/inner tags, active string transfer/clone, zeroed inactive
    payload); internal owned rows use the 48-byte six-qword layout (`outer
    tag, mid tag, inner tag, ptr, len, owned flag`), native SysV passes and
    returns 40-byte values through `byval`/hidden `sret`, and wasm32 uses a
    40-byte sret out buffer plus flattened fields (outer, mid, and inner tags,
    32-bit pointer, length). D370 additionally admits standalone
    `Option[Option[Option[Option[Str]]]]` values and their
    `List[Option[Option[Option[Option[Str]]]]]` rows (including recursively
    nested lists and `Option[List[...]]` compositions) as 48-byte
    `%T.COptionOptionOptionOptionStr = type { i64, %T.COptionOptionOptionStr }`
    C values: every tag normalizes `0`=`Some`/non-zero=`None`, any inactive
    outer/mid/inner tag zeroes all deeper `Option` aggregates without
    transferring or cloning a string, and outer `Some` delegates to the D369
    depth-three conversion (normalized deeper tags, active string
    transfer/clone, zeroed inactive payload); internal owned rows use the
    56-byte seven-qword layout (`outer tag, tag2, tag3, inner tag, ptr, len,
    owned flag`), native SysV passes and returns 48-byte values through
    `byval`/hidden `sret`, and wasm32 uses a 48-byte sret out buffer plus
    flattened fields (four tags, 32-bit pointer, length). D371 generalizes
    this profile to direct nested affine `Str` options of depths two through
    sixty-three on all three targets (D422 raises the bound from thirty-one):
    the
    `%T.COption...Str = type { i64, prev }` named chain is emitted dynamically
    up to the deepest depth in use, C values and list rows are
    `8*(depth+2)` bytes, internal owned rows are `8*(depth+3)` bytes,
    conversion recurses per depth (delegating at the innermost level to the
    D101 `Option[Str]` conversion) so any inactive tag zeroes all deeper
    aggregates without transferring or cloning and an all-`Some` value
    transfers or clones once, native SysV passes and returns wider aggregates
    through `byval`/hidden `sret`, and wasm32 uses an `8*(depth+2)`-byte sret
    out buffer plus `depth` flattened tag fields, a 32-bit pointer, and
    length; depth thirty-two or deeper remains rejected. D372 additionally
    admits standalone `Result[Option[Str], Option[Str]]` values and their
    `List[Result[Option[Str], Option[Str]]]` rows (including recursively
    nested lists and `Option[List[...]]` compositions) as 32-byte
    `%T.CResultOptionStr = type { i64, %T.COptionStr }` C values: the result
    tag normalizes `0`=`Ok`/non-zero=`Err` to `0`/`1` and the active option
    tag independently normalizes `0`=`Some`/non-zero=`None` to `0`/`1`, an
    active `Some` transfers an owned buffer or clones a borrowed literal
    through `octo_str_clone`, and option `None` zeroes `ptr`/`len` and the
    owned flag without taking ownership; internal owned result rows use the
    40-byte five-qword layout (`result tag, option tag, ptr, len, owned
    flag`), native SysV passes and returns 32-byte values through
    `byval`/hidden `sret`, and wasm32 uses a 32-byte sret out buffer plus
    flattened fields (result tag, option tag, 32-bit pointer with padding,
    length). D373 extends the profile to asymmetric
    `Result[Option[Str], Str]` and `Result[Str, Option[Str]]` values and
    `List[Result[...]]` rows (including nested lists and `Option[List[...]]`
    compositions): an `Option[Str]` side normalizes its option tag, transfers
    or clones the active string, and canonicalizes `None`; a plain `Str`
    side ignores any incoming option tag, emits canonical tag `0`, takes
    ownership of the active buffer, and uses the same 32-byte C aggregate;
    the internal owned result layout places a plain `Str` payload at the
    shared payload start. D374 extends the profile to
    `Option[Result[Option[Str], Option[Str]]]`,
    `Option[Result[Option[Str], Str]]`, and
    `Option[Result[Str, Option[Str]]]` values and `List[...]` rows
    (including nested lists and `Option[List[...]]` compositions) as
    40-byte `%T.COptionOptionStrResult = type { i64, %T.CResultOptionStr }`
    C values with layout `{outer tag, result tag, option tag, ptr, len}`
    and 48-byte internal owned rows: the outer tag normalizes
    `0`=`Some`/non-zero=`None` to `0`/`1`, `None` zeroes the inner result,
    option tag, `ptr`, and `len` without transfer or clone, and `Some`
    delegates to the D372/D373 conversion; native SysV passes and returns
    40-byte values through `byval`/hidden `sret`, and wasm32 uses a 40-byte
    sret out buffer plus flattened outer/result/option tags, 32-bit pointer
    with padding, and length. D452 extends the nested enum-shaped
    compositions to direct `Str` and `Option[Str]` sides:
    `Option[Option[Result[Str, Str]]]` and `Option[Option[Result[Int, Str]]]`
    (5-word/40-byte rows), `Option[Option[Result[Option[Str], Str]]]`
    (6-word/48-byte rows), `Option[Result[Option[Str], Int]]`,
    `Option[Result[Result[Int, Str], Result[Int, Str]]]` (5-word rows), and
    the corresponding `List[...]` rows (including
    `List[Result[Int, Option[Str]]]` and
    `List[Result[Option[Int], Option[Str]]]`). D453 lifts the D452
    dedicated-class restriction so direct `Str` sides in generic `Result`
    pairs and depth-two-through-sixty-three affine `Str` option-chain sides
    compose inside `EnumOption`/`EnumResult` rows: 6-word/48-byte
    `Option[Result[Option[Option[Str]], Str]]`, 5-word/40-byte
    `Result[Option[Option[Str]], Option[Option[Str]]]`, 8-word/64-byte
    `Option[Option[Result[Option[Option[Option[Str]]], Int]]]`, 3-word
    `Result[Shape, Str]`, 4-word `Result[Rec, Str]` (affine struct `Rec`),
    and 5-word `Result[Vector[Int, 4], Str]`, with corresponding `List[...]`
    rows. D455 admits `Option[List[T]]` composite sides over C-ABI-safe list
    elements: 4-word `Result[Option[List[Int]], Str]` (`{res,opt,ptr,len}`
    for `Ok(Some)` and `{res,ptr,len,0}` for `Err(Str)`), 4-word
    `Result[Option[Str], Option[List[Int]]]` (leading result and option tags
    followed by a two-word payload), 5-word
    `Option[Result[Option[List[Int]], Str]]`, 6-word
    `Option[Result[Option[Option[Str]], Option[List[Int]]]]`, 4-word
    `Option[Option[List[Int]]]`, and 4-word
    `Result[Option[List[Str]], Option[List[Str]]]`, with corresponding
    `List[...]` rows whose list elements use the same two-word `{ptr, len}`
    payload and stride. D456 extends list composite sides to bare `List[T]`
    over C-ABI-safe list elements: 3-word `Result[List[Int], Str]` and
    `Result[List[Str], List[Int]]` (one tag plus two payload words), 4-word
    `Option[Result[List[Int], Str]]` and `Result[Option[Str], List[Int]]`,
    and 5-word `Option[Result[List[Str], Option[List[Int]]]]`, with
    corresponding `List[...]` rows using the same two-word `{ptr, len}`
    payload. Dedicated `StrResult`/`MixedStrResult`/`OptionStrResult` classes
    keep precedence, and `Option`-over-`Str` chains deeper than depth
    sixty-three stay rejected. List sides over C-ABI-unsafe element types
    (such as `Result[List[Vector[Int, 17]], Str]`), `Result` over other
    unsupported payload pairs, and option chains deeper than depth
    sixty-three remain rejected; internal `Result` layout is unchanged.
  - Standalone and list-element scalar structural tuples
    (D349/D350/D417/D423/D445/D446/D447, C ABI only) admit any arity of at
    least two elements that are each `Bool`, `Int`, a nested scalar structural
    tuple of the same profile, a fixed-width scalar vector `Vector[Int|Bool, N]`
    with `1 <= N <= 16`, a scalar user struct satisfying the D435 profile
    (non-empty fields each `Int`, `Bool`, nested scalar user struct, scalar
    structural tuple, fixed-width scalar vector, or scalar-payload user enum),
    or a scalar-payload user enum satisfying the D447 profile (variant fields
    each `Int`, `Bool`, nested scalar user struct, scalar structural tuple,
    fixed-width scalar vector, or scalar-payload user enum, with at least one
    variant) (D445/D446/D447; recursively
    flattened by D423/D445/D446/D447 to one C word per scalar leaf, vector
    lane, or embedded scalar-enum leaf word; every level needs at least two
    fields) as extern/export parameters and
    returns and as C-ABI list elements (`List[T]`, recursively nested lists,
    and `Option[List[...]]` compositions). D351 additionally accepts standalone
    `Option`/`Result` payloads of exactly two-element scalar tuples
    (`Option[(Int|Bool, Int|Bool)]` and
    `Result[(Int|Bool, Int|Bool), (Int|Bool, Int|Bool)]`), and D352 accepts
    those tuple-backed `Option`/`Result` values as C-ABI list elements
    (`List[Option[...]]`, `List[Result[...]]`, recursively nested lists, and
    `Option[List[...]]` compositions). D420 lifts the payload bound to any
    scalar tuple arity: wider tuples act as standalone `Option`/`Result`
    payloads and as `List[Option[...]]`/`List[Result[...]]` rows using
    `%T.COptionTuple_<N>`/`%T.CResultTuple_<Ok>_<Err>` rows of
    `1 + max(payload tuple words)` `i64` words that mirror the D351 legacy
    layout (normalized outer tag, active tuple words, zeroed inactive and
    short-side words, `Bool` normalization in both directions), while
    flat two-element payloads keep the legacy 24-byte
    `%T.COptionTuple`/`%T.CResultTuple = type { i64, %T.CTuple2 }` rows.
    D423 extends those payload rows and standalone/list values to nested
    scalar tuples, with each payload or standalone tuple width equal to its
    flattened scalar-leaf count (a nested tuple has at least three leaves, so
    it always uses the widened named rows keyed by leaf count). Other tuple
    positions and non-scalar leaves stay rejected. Each value
    and plain list row maps to a named `%T.CTuple<N> = type { i64, ... }`
    row with one word per flattened scalar leaf or vector lane (`N` is the
    recursive flattened word count, D423/D445), emitted only when used, with
    `Int` leaves copied directly and `Bool` leaves normalized to `0`/`1` in
    both directions (`zext i1` outward, non-zero-to-true inward at standalone
    and list conversion sites); nested tuples are flattened in depth-first
    field order on the C side and rebuilt recursively into their internal
    nested LLVM structs on the octo side, fixed-width scalar vector elements
    convert through the D415 scalar-vector C-row helpers with a scalar vector
    element contributing its lane count to the tuple arity and each `Bool`
    lane to `Bool` normalization, scalar user struct elements (D446)
    convert through the scalar-user-struct C-row helpers with a struct element
    contributing its flattened D435 leaf count to the tuple arity and each
    struct `Bool` leaf to `Bool` normalization, and scalar-payload user enum
    elements (D447) convert through the scalar-user-enum C-row helpers with an
    embedded enum element contributing its internal leaf width
    `1 + max_fields` (`c_abi_scalar_user_enum_leaf_words`; tag-only enums one
    word, wider enums one tag plus widest payload words) to the tuple arity
    and each enum payload `Bool` leaf, variant tag, and inactive word normalized
    or zeroed by the enum-aware conversion; standalone scalar user enum C rows
    keep the padded `max(2, 1 + max_fields)` width. The same embedded leaf
    width applies to scalar-payload user enum fields of scalar user structs,
    scalar structural tuple elements, and scalar-payload user enum variant
    fields (D447), while scalar user structs and scalar user enums recurse
    through those positions; list rows use the same `N`-word stride on both
    sides. Affine structural tuples keep their own
    profile: a tuple is affine only when a recursive `Str` leaf exists through
    a nested tuple, affine user struct, or affine-payload user enum, so
    `(Leaf, Int)` with scalar struct `Leaf` is a scalar tuple while
    `(Aff, Int)` with affine struct `Aff` remains affine (D443/D446/D447).
    Native SysV placement is owned by the shared `abi.rs` planner:
    tuples with two flattened scalar leaves pass and return two GP words
    directly (without `byval`/`sret` when both words fit the remaining GP
    slots, otherwise whole-value `byval`/inline stack spill per D393), while
    tuples with three-or-more flattened leaves (including every nested
    tuple) are memory-passed (`byval` parameter and hidden `sret` return)
    through the shared planner. Internal wide tuple returns use
    internal `sret`, and `%T.CTuple2` rows stay 16 bytes. wasm32 lowers
    standalone values to a flattened out-pointer-plus-`N`-`i64` JS
    convention (flattened scalar leaves, D423) and list rows through the
    shared `%T.CList` conversions. D351
    standalone tuple-backed options/results map to 24-byte
    `%T.COptionTuple`/`%T.CResultTuple = type { i64, %T.CTuple2 }`
    aggregates with tag `0`/`1` normalization, zeroed inactive `Option`
    payloads, and the same `Bool` normalization on the active tuple fields;
    native SysV uses `byval`/hidden-`sret` memory passing, while wasm32 uses
    a 24-byte sret out buffer plus three flattened `i64` arguments (tag and
    two tuple fields). D352 reuses those 24-byte rows as C-ABI list elements:
    `List[Option[tuple]]`/`List[Result[tuple, tuple]]` and nested list rows
    normalize tags and `Bool` fields on both C-to-internal and
    internal-to-C conversions, zero inactive `Option` payloads, and honor
    differing `Ok`/`Err` tuple shapes. Tuples remain copy values with
    unchanged internal layout and semantics.
  - Standalone and list-element scalar user structs (D353/D354/D416/D435, C ABI
    only) admit a struct definition with at least one field, each of type
    `Int`, `Bool`, a nested scalar user struct, a scalar structural tuple of
    the D349/D417 profile, or a fixed-width scalar vector `Vector[Int|Bool, N]`
    with `1 <= N <= 16` (D435; the field types compose recursively), as
    extern/export parameters and returns and as C-ABI list elements. D435
    flattens every field recursively to scalar leaves in depth-first order
    (matching the internal LLVM/owned qword layout): each struct name maps to a
    `%T.CStruct_<Name> = type { i64, ... }` row with
    `max(2, leaf_count)` words emitted only when a C-ABI signature uses it,
    where `leaf_count` sums field leaf counts (`Int`/`Bool` = 1, nested struct
    = its leaf count, scalar tuple = its flattened arity, scalar vector = its
    lane count), nested tuple/vector C helper rows are emitted through the
    recursing collectors, a one-leaf row keeps an absent second word zeroed in
    both directions, and `Bool` leaves normalize to `0`/`1` in both directions
    (`zext i1` outward, non-zero-to-true inward). Scalar-field structs are
    copy values with no string or list ownership, and internal struct layout
    (one qword per field) is unchanged. Native SysV placement is owned by the
    shared `abi.rs` planner: one- or two-leaf structs pass and return their
    two words directly in general-purpose registers without `byval` or
    hidden `sret` when both words fit the remaining GP slots, and spill the
    whole 16-byte value as a `byval` stack argument when fewer than two slots
    remain (D393); three-or-more-leaf structs cross by memory (`byval`
    parameter and hidden `sret` return, D435). Internal owned returns keep
    registers through three qwords and use internal `sret` above that.
    wasm32 lowers a scalar struct value to an out-pointer plus one flattened
    `i64` JS argument per C row word (`max(2, leaf_count)`, D435). D420 lifts the
    `Option`/`Result` payload bound to any scalar struct field count: wide
    structs act as standalone `Option`/`Result` payloads and as
    `List[Option[...]]`/`List[Result[...]]` rows using
    `%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>` rows of
    `1 + max(struct C words)` `i64` words (normalized outer tag, normalized
    active-side `%T.CStruct_<Name>` words, zeroed inactive and short-side
    words), while one-/two-field payloads keep the legacy 24-byte
    `%T.COptionStruct`/`%T.CResultStruct` rows. D354/D416 also map these scalar structs as
    C-ABI list elements (`List[S]`, recursively nested lists, and
    `Option[List[S]]` compositions): C rows use the
    `max(2, field_count)`-word `%T.CStruct_<Name>` layout while internal
    owned rows keep the struct layout stride (`8 * field_count` bytes), so
    conversions are stride-aware and normalize `Bool` words and absent
    second words in both directions. D355 also maps one- or two-field scalar
    structs as standalone `Option[S]` and `Result[S1, S2]`
    C-ABI payloads: each value is a 24-byte
    `%T.COptionStruct`/`%T.CResultStruct = type { i64, i64, i64 }` aggregate
    emitted only when used, with tag `0` for `Some`/`Ok`, non-zero tags
    normalized to `1` for `None`/`Err`, active payload struct words following
    the D353 field/word/`Bool` normalization rules, and inactive payload
    words zeroed in both directions. Native SysV passes and returns these
    24-byte values through `byval`/hidden-`sret` memory, while wasm32 uses an
    out-pointer plus three flattened `i64` JS arguments (tag and two payload
    words). D356 also maps those struct-payload `Option`/`Result` values as
    C-ABI list elements (`List[Option[S]]`/`List[Result[S1, S2]]`, recursively
    nested lists, and `Option[List[...]]` compositions): C rows are always the
    fixed 24-byte `%T.COptionStruct`/`%T.CResultStruct` layout while internal
    owned rows use the enum layout stride (16 bytes when the widest variant
    payload is a one-field struct, 24 bytes for a two-field payload), so
    conversion is stride-aware and normalizes tags/`Bool` fields and zeroes
    inactive/absent words in both directions. D420 widens struct-payload
    `Option`/`Result` rows over structs with three or more fields to
    `1 + max(struct C words)` words with matching list strides. Zero-field
    structs and non-scalar fields remain rejected.
  Standalone and list-element affine user structs (D426/D438/D440, C ABI
  only) admit a struct definition with at least one field, every field `Str`,
  an admissible scalar user-struct field (nested scalar user struct, scalar
  structural tuple, or fixed-width scalar vector `Vector[Int|Bool, N]` with
  `1 <= N <= 16`, D435 profile), an affine structural tuple (D439 profile,
  D440), or a scalar-payload user enum (D444 profile), and at least one `Str`
  leaf recursively (D438), as extern/export
  parameters and returns
  and as C-ABI list elements (`List[S]`, recursively nested lists, and
  `Option[List[...]]` compositions). Each struct name maps to a
  `%T.CStructAffine_<Name> = type { i64, ... }` row of `max(3, words)` words
  emitted only when a C-ABI signature uses it: scalar fields flatten
  depth-first to one word per scalar leaf (`Bool` leaves normalize to `0`/`1`),
  `Str` fields occupy `{ptr, len}` two words in declaration order (D438), and
  affine structural tuple fields contribute their flattened tuple row words
  with recursive `Str` transfer/cloning and `Bool` normalization (D440),
  scalar-payload user enum fields contribute their `max(2, 1 + widest
  variant)` scalar-leaf `%T.CEnum`/`%T.CEnum_<Name>` row words with tag and
  `Bool` normalization and zeroed inactive words (D444), with
  rows shorter than three words zero-padded in both directions. `%T.CStructAffine_<Name>` rows always
  cross by memory on native SysV (`byval` parameter and hidden `sret` return,
  through the shared `abi.rs` `is_c_abi_affine_struct_type`/
  `c_abi_affine_struct_c_words`/`c_abi_affine_struct_passing` descriptors),
  while wasm32 uses an out-pointer plus one flattened `i64` argument per row
  word. Ownership transfers owned `Str` buffers and clones borrowed literals
  with `octo_str_clone`; incoming C `Str` words become owning internal `Str`
  values, affine-struct export arguments take ownership of their `Str`
  buffers, and exported returns are caller-owned. List rows use the padded C
  stride against the internal struct layout stride.
  `Option[Rec]`/`Result[S1, S2]` values and their `List[Option[Rec]]`/
  `List[Result[S1, S2]]`, nested-list, and `Option[List[...]]` rows over
  affine user structs are admitted by D427 (over the D426/D438/D440 struct
  profile):
  `%T.COptionStruct_<Name>` rows
  hold `1 + max(affine C words)` normalized `i64` words (at least four) and
  `%T.CResultStruct_<Ok>_<Err>` rows hold `1 + max(ok C words, err C words)`
  words, where the leading word is the normalized `0`/`1` tag and the active
  side uses its `%T.CStructAffine_<Name>` word layout (mixed scalar/affine
  struct `Result` sides are allowed). Only the active side's `Str` buffers
  are transferred or cloned with `octo_str_clone`; inactive `None`/short-side
  words are zeroed and incoming active `Str` words become owning internal
  values, with the struct payload padded to the wider C side in both
  directions. Standalone rows cross by memory through shared `abi.rs` SysV
  `byval`/hidden-`sret` descriptors and wasm32 uses an out-pointer plus one
  flattened `i64` per row word, while list rows use the padded C stride
  against the internal enum layout stride.
  Mixed plain `Int`/`Bool` and scalar or affine user-struct `Result` sides
  (`Result[struct, Int|Bool]` and reversed) are admitted by D430 as standalone
  values and `List[Result[...]]` rows: the plain side contributes two
  `{value, 0}` C words with `Bool` normalized to `0`/`1` in both directions,
  narrow struct rows keep `%T.CResultStruct`, wider rows use
  `%T.CResultStruct_<Ok>_<Err>` with plain-side tags `Int`/`Bool`, active-side
  words are padded and inactive/short-side words zeroed, and any affine struct
  side makes the value and its list rows non-Copy owned/caller-owned with
  active-side `Str` transfer/clone and cleared drop flags after conversion.
  Affine structural tuples with at least two elements, at least one `Str` leaf
  recursively, and every element `Int`/`Bool`/`Str`, a nested scalar user
  struct (D435 profile), a scalar structural tuple (D417/D423 profile), a
  fixed-width scalar vector `Vector[Int|Bool, N]` with `1 <= N <= 16`, a
  nested affine structural tuple (D428/D439), an affine user struct (D440
  profile), an affine-payload user enum (D441 profile), or a scalar-payload
  user enum (D444 profile) are admitted as
  extern/export parameters and returns, C-ABI list elements (`List[T]`,
  nested lists, and `Option[List[...]]` compositions), and `Option`/`Result`
  payload values and `List[Option[...]]`/`List[Result[...]]` rows (mixed
  scalar/affine tuple `Result` sides allowed). Each tuple maps to
  `%T.CTupleAffine<W> = type { i64, ... }` with `W = Int/Bool leaves + 2 * Str
  leaves` C words (`{ptr, len}` for `Str`), where a nested scalar aggregate
  element contributes its flattened scalar leaf count, a nested affine user
  struct or affine-payload user enum element contributes its own full
  recursive `%T.CStructAffine_<Name>`/`%T.CEnumAffine` row words (D443), a
  scalar-payload user enum element contributes its `max(2, 1 + widest
  variant)` `%T.CEnum`/`%T.CEnum_<Name>` row words (D444), and
  nested affine tuples recurse (D439), and always crosses by memory on native
  SysV (`byval`
  parameter and hidden `sret` return through shared `abi.rs`
  `is_c_abi_affine_tuple_type`/`c_abi_tuple_c_words`/
  `c_abi_affine_tuple_passing` descriptors), while wasm32 uses an out-pointer
  plus one flattened `i64` argument per row word. Nested scalar aggregate
  elements occupy their internal layout offsets and copy flattened leaf words
  directly, normalizing `Bool` leaves in both directions (D439); nested
  affine user struct and affine-payload user enum elements convert through
  the shared struct/enum row helpers with recursive `Str` transfer/cloning,
  `Bool` normalization, and tag normalization (D443); scalar-payload user
  enum elements convert through the scalar enum row helpers with tag and
  `Bool` normalization and zeroed inactive words (D444). `Bool` leaves normalize to
  `0`/`1` both ways; owned `Str` buffers transfer and borrowed literals clone
  with `octo_str_clone`, and inbound C `Str` words become owning internal
  values. Tuple-payload `Option`/`Result` rows use
  `%T.COptionTuple_A<W>`/`%T.CResultTuple_<OkTag>_<ErrTag>` rows sized
  `1 + max(side C words)` where an affine side is tagged `A<W>` and a scalar
  side uses its flattened arity, with the leading normalized `0`/`1` tag,
  active-side padding to the wider C side, zeroed inactive/short-side words,
  and padded C list strides against the internal enum layout stride.
  Standalone and list-element fixed-width scalar vectors (D415, C ABI only)
    admit `Vector[Int, N]` and `Vector[Bool, N]` with lane count `N` in
    `1..=16` as extern/export parameters and returns and as C-ABI list
    elements (`List[Vector[...]]`, recursively nested lists, and
    `Option[List[...]]` compositions). Each value and plain list row maps to a
    named `%T.CVector_<N> = type { i64, ... }` aggregate of `N` `i64` words
    (one word per lane, emitted only when used and shared by equal lane
    counts); `Bool` lanes normalize to `0`/`1` in both directions (non-zero
    to true inward, zero/one mask outward). Native SysV placement is owned by
    the shared `abi.rs` planner: one- and two-lane vectors use general-purpose
    slots directly, while three-or-more-lane vectors are memory-passed
    (`byval` parameter and hidden `sret` return). LLVM and owned x86-64 share
    the classification and placement; wasm32 uses the same flattened/sret
    conventions as the other scalar aggregates, and list rows go through the
    shared `%T.CList` conversions. D421 also admits scalar vectors as
    `Option`/`Result` payloads and C-ABI list rows: payloads use
    `lanes.max(2)` C words (a zeroed pad word for one-lane vectors),
    `Option[Vector[T, N]]` rows use `%T.COptionVector_<N>` with
    `1 + max(2, N)` `i64` words, and
    `Result[Vector[OkT, OkN], Vector[ErrT, ErrN]]` rows use
    `%T.CResultVector_<OkN>_<ErrN>` with
    `1 + max(ok_words, err_words)` `i64` words; word 0 is the normalized
    outer tag (`0` `Some`/`Ok`, non-zero to `1`), active payload words
    normalize `Bool` lanes and zero padding words, inactive `None` and short
    or inactive `Result` sides zero remaining words, and native placement uses
    `abi.rs` memory-passed sizing (`byval`/hidden `sret`) with stride-aware C
    (`1 + max(2, N)` words) and internal (`1 + N` qwords) list rows. Other
    vector element types, lane counts outside `1..=16`, nested vector
    `Option`/`Result` payloads, and Rust-ABI vector signatures remain
    rejected. Vectors stay copy values with unchanged internal layout and
    semantics.
  Affine-payload user enums (D346/D347/D431/D437/D441/D442, C ABI list elements and
  standalone parameters and returns) are mapped as
  list elements (`List[E]`, recursively nested `List[List[E]]`, and composed
  with scalar `Option[List[...]]` and other existing list element types) and
  as standalone parameters and returns (D347). An
  eligible affine user enum has at least one variant, every variant has zero
  or more fields of type `Int`, `Bool`, `Str`, a nested scalar user struct
  (D435 profile), a scalar structural tuple (D417/D423 profile), a
  fixed-width scalar vector `Vector[Int|Bool, N]` with `1 <= N <= 16`, an
  affine structural tuple (D439 profile, D441), a nested affine user struct
  (D442 profile, D442), a nested affine-payload user enum (D442 profile,
  D442), or a scalar-payload user enum (D444 profile), and at least one
  variant contains a `Str` leaf directly or through a
  nested affine user struct, affine-payload user enum, or affine structural
  tuple (D437/D441/D442). Each value maps to a flattened C
  row of `max(3, 1 + widest variant C payload words)` `i64` words (tag word
  plus one word per flattened scalar leaf and two per `Str` in field order:
  `Int`/`Bool` fields and the scalar leaves of nested scalar user struct,
  scalar structural tuple, and fixed-width scalar vector fields flatten
  depth-first, D437; affine structural tuple fields contribute their recursive
  tuple row words, D441; nested affine user struct and affine-payload user enum
  fields contribute their own recursive full C row words, D442; scalar-payload
  user enum fields contribute their `%T.CEnum`/`%T.CEnum_<Name>` row words,
  D444): rows that fit
  exactly three words use `%T.CEnumAffine = type { i64, i64, i64 }`, wider
  multi-field rows use `%T.CEnumAffine_<Name> = { i64, ... }` (D431). Tag is
  the variant index; unit variants store zero payload words; active fields
  write their flattened words in order (nested scalar aggregate fields flatten
  depth-first to scalar leaves; every `Bool` leaf normalizes non-zero to
  `0`/`1`; a `Str` field stores `{ptr, len}`, transferring an owned buffer or
  cloning a borrowed literal with `octo_str_clone`); inactive and trailing
  words are zeroed. Incoming out-of-range tags normalize to the last variant
  and non-zero `Bool` fields normalize to true in both directions; an active
  incoming `Str` field takes ownership of its buffer. The owned internal row
  is `{tag, fields...}` with `Int`/`Bool` one qword and `Str` three qwords
  `{ptr, len, owned}` at the variant's computed layout offsets; nested scalar
  aggregate fields occupy their depth-first leaf qwords, matching the C leaf
  order (D437); affine structural tuple fields occupy their tuple layout
  qwords with three-qword owned `Str` leaves, matching the C tuple row order
  (D441); nested affine user struct and affine-payload user enum fields occupy
  their internal layout qwords with three-qword owned `Str` leaves, matching
  the nested struct/enum C row order (D442); scalar-payload user enum fields
  occupy their scalar enum internal layout qwords and convert through the
  scalar enum row helpers, normalizing tags and `Bool` leaves and zeroing
  inactive words (D444). Standalone
  affine user-enum parameters and returns use the same C row with SysV
  `byval`/hidden-`sret` memory passing natively and aggregate value lowering
  on wasm32, transferring/cloning `Str` fields and normalizing tags and
  `Bool` fields identically. `%T.CEnumAffine` (or a wider
  `%T.CEnumAffine_<Name>`) is emitted only when a C-ABI signature or
  declaration uses it; the freestanding wasm32 fixture exercises standalone
  affine user-enum values and list rows (D348, D431, D437), and the freestanding
  wasm runtime supplies `memset`/`memcpy`/`memmove`/`memcmp` for
  compiler-generated optimization libcalls (D348).
  Affine-payload user enums are also admitted by D429/D431/D437 as `Option[E]`/
  `Result[E1, E2]` payload values and `List[Option[E]]`/`List[Result[E1, E2]]`
  rows (including mixed scalar/affine-enum `Result` sides and plain
  `Int`/`Bool` mixed `Result` sides), and D432 admits nested `Option`/`Result`
  compositions whose leaves are plain `Int`/`Bool`, scalar-payload user
  enums, or affine-payload user enums (for example `Option[Option[E]]`,
  `Option[Result[E, Int]]`, `Result[Option[E], E2]`, and
  `Result[Option[Unit], Option[Unit]]`) as standalone values, list rows, and
  extern/export signatures; nested scalar user struct, scalar structural
  tuple, fixed-width scalar vector, affine structural tuple, nested affine
  user struct, and nested affine-payload user enum variant fields are part of
  the D437/D441/D442 profile while other affine aggregate (`Option`/`Result`/
  list) or scalar-payload user-enum fields remain rejected. An
  affine payload contributes its full flattened
  `%T.CEnumAffine`/`%T.CEnumAffine_<Name>` C row words, so
  `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows widen to
  `1 + max(payload C words)` words with the leading normalized `0`/`1` tag;
  only the active side's `Str` buffers transfer or clone with
  `octo_str_clone`, inactive `None`/short-side words are zeroed, incoming
  active `Str` words become owning internal values, and the affine payload is
  zero-padded to the wider C side in both directions. Forward LLVM
  conversions branch (`cond_br`) so an inactive affine payload is never
  cloned or consumed, while reverse conversions stay branchless because
  inactive payloads are not dropped. Affine-enum `Option`/`Result` values and
  their list rows are non-Copy owned/caller-owned in machine IR and owned
  code, so extern arguments lower to
  `CallArg::Owned(OwnedVal::Local)` and owned codegen clears the enum drop
  flag after conversion; standalone rows cross by memory through shared
  `abi.rs` SysV `byval`/hidden-`sret` descriptors and wasm32 uses an
  out-pointer plus one flattened `i64` per row word with padded C list
  strides against the internal enum layout stride.
  Structs other than standalone scalar user structs with `Int`/`Bool`, nested
  scalar user struct, scalar structural tuple, fixed-width scalar vector, or
  scalar-payload user enum fields and list elements of those structs
  (D353/D354/D416/D435/D447), standalone affine user
  structs with `Str`, `Int`/`Bool`, nested scalar user struct, scalar
  structural tuple, fixed-width scalar vector, or affine structural tuple
  fields containing at least one `Str` leaf and their list elements
  (D426/D438/D440), standalone
  `Option`/`Result` payloads of scalar user structs of any field count
  (D355/D420), and list rows of those struct-payload `Option`/`Result`
  values (D356/D420), `Option`/`Result` payloads of affine user structs
  (D427, including D430 mixed plain `Int`/`Bool` and user-struct `Result`
  sides),
  standalone `Option`/`Result` payloads of
  scalar-payload or affine-payload user enums or built-in scalar
  `Option`/`Result` payloads (D357/D361/D429), list rows of those
  enum-payload `Option`/`Result` values (D358/D362/D419/D429, including
  built-in scalar `Option`/`Result` payloads, any-width scalar user enums,
  and affine user enums),
  user enums with fields beyond `Int`/`Bool`/`Str`, nested scalar user
  struct, scalar structural tuple, fixed-width scalar vector, affine
  structural tuple, or scalar-payload user enum fields (as list elements,
  standalone signatures, or `Option`/`Result` payloads), structural tuples
  other than
  standalone/list-element scalar tuples with at least two `Int`/`Bool`
  elements and standalone/`List[Option[...]]`/`List[Result[...]]`
  `Option`/`Result` payloads of scalar tuples of any arity, and affine
  structural tuples with `Int`/`Bool`/`Str`, nested scalar user struct,
  scalar structural tuple, fixed-width scalar vector, nested affine user
  struct, affine-payload user enum, or scalar-payload user enum elements and
  at least one `Str` leaf and their list and `Option`/`Result` payloads
  (D349–D352, D417, D420, D428, D439, D443, D444), mixed
  scalar/`Str` `Result` values beyond standalone signatures,
  `List[Result[...]]` rows, standalone `Option[Result[Int|Bool, Str]]`/
  `Option[Result[Str, Int|Bool]]` values (D366), their
  `List[Option[Result[...]]]` rows, standalone `Option[Result[Str, Str]]`
  values (D367), their `List[Option[Result[Str, Str]]]` rows (such as
  `Result[Option[Result[...]], ...]`), list `Result` sides over
  C-ABI-unsafe element types (not admitted by D456, such as
  `Result[List[Vector[Int, 17]], Str]` and
  `List[Result[Str, List[Vector[Int, 17]]]]`),
  option chains deeper than depth sixty-three inside `Result` (D372/D373),
  nested scalar option chains deeper than depth sixty-three
  (including as list elements), affine direct nested `Str` options deeper
  than depth sixty-three (D371, D422), and `ref`/`mut ref`
  parameters are not ABI-mapped in either ABI
  mode; the native Rust ABI still maps only `Int`, `Bool`, and borrowed `Str`
  parameters.
- **Native Rust ABI mapping (D026):** `Int` <-> Rust `i64`; `Bool` <-> Rust
  `bool` (`zeroext i1`); a borrowed `Str` parameter <-> Rust `&str`, lowered as
  two LLVM arguments `(ptr, i64)` in declarations, calls, and export wrappers
  (no `%T.CStr`); `Str` returns are rejected (`E0009`) because Rust `String`
  is allocator- and layout-bound; return/parameter types are otherwise limited
  to `Int`, `Bool`, and borrowed `Str`. Rust `#[repr(Rust)]` aggregates,
  enums, `Option`, `Result`, and `String` are deliberately out of this slice
  after measuring their ABI lowering (`ptr`/sret conventions) on the pinned
  compiler. Exported Rust ABI wrappers pass a non-owned octo `Str` for
  borrowed `&str` inputs; no allocation or ownership transfer occurs in this
  mode. Extern-call interpretation/proof boundaries are the same as for `"C"`.
- **Linking octo -> Rust (D018, D025):** `octo build`/`octo run` accept
  repeatable `--link <library>` arguments after the octo object and before
  the runtime. Rust `cdylib` shared libraries are the supported recipe for
  `std` crates; linking adds `--export-dynamic` plus a generated version
  script that exports only the ten octo runtime C ABI symbols (hiding octo
  internals, `rust_eh_personality`, and `core` symbols from the dynamic
  table) and an rpath so the library can call octo runtime symbols and the
  executable is relocatable across working directories. Normal Rust `std` staticlibs are not supported in that
  direction because their panic/unwind symbols collide with the octo runtime.
  The driver does not invoke Cargo automatically; users build the Rust artifact
  first (D020).
- **Linking Rust -> octo (D022–D023):** `octo build <file> --library [-o
  <path>]` emits library-mode IR (no `@main`; all octo functions and
  drop/clone helpers `internal`; string/trap constants `private`; only explicit
  `export` wrappers global) and archives the single octo object as a static
  archive (default `lib<stem>.a`). No runtime is bundled. `octo runtime
  --host -o <path>` writes the embedded host-compatible runtime archive built
  from the same `octo_*` implementation without the panic handler or
  `rust_eh_personality` shim. A Rust `std` host links octo library archives
  first and `libocto_runtime_host.a` last, exactly once, so several octo
  libraries and the host's own panic/unwind runtime coexist without symbol
  clashes and share one leak counter. `--library` cannot be combined with
  `--link`; `octo emit --emit=ll --library` prints the exact library-mode IR.
- **Generated native Rust crate (D027):** `octo build <file> --rust-crate
  <dir>` (implies `--library`) writes a self-contained Rust package for the
  file's `export "Rust"` functions: `Cargo.toml` (package
  `octo_<sanitized-stem>`, `rust-version = "1.96"`, standalone
  `[workspace]`), `build.rs` linking the octo archive plus
  `libocto_runtime_host.a` from `<dir>/lib/`, and `src/lib.rs` with an
  `unsafe extern "Rust"` block bound by `#[link_name]` to the unmangled octo
  symbols, public `#[inline] pub fn` wrappers over plain Rust types, and
  `pub const OCTO_NATIVE_ABI = "rust-1.96.0-x86_64-unknown-linux-gnu"`. Rust
  consumers add it as a Cargo path dependency and call
  `octo_<stem>::name(...)` directly; no `extern "C"` or `#[repr(C)]` shim is
  generated. `--rust-crate` rejects `-o`/`--link` and fails clearly when there
  are no `export "Rust"` functions. The compiler writes files only and never
  invokes Cargo or discovers manifests.
- **Interpreter/proof boundary (D019):** native execution is authoritative.
  The MIR interpreter evaluates arguments and then reports a source-located
  `external function ... cannot be called by the interpreter; use native
  execution` error; `octo trace`/`octo test` do not simulate Rust calls.
  Extern calls are outside the proof-lite fragment, so clauses depending on
  them remain `unknown` (`tests/prove/extern_unknown`); all octo runtime
  checks continue to run. Exported octo functions remain ordinary functions
  for the interpreter and proof-lite.
- **Workflow (D020, D024, D028):** `examples/rust_bridge/` is a standalone
  Cargo `cdylib` example with a small `OctoStr` ABI shim;
  `examples/rust_interop.octo` calls it via `--link`.
  `examples/rust_library.octo` exports C-ABI functions (including
  `List[Int]`/`List[Bool]`/`List[Str]`/nested-list transfers plus scalar
  `Option`, affine `Option[Str]`, affine `Option[List[T]]`, scalar `Result`,
  and affine `Result[Str, Str]` transfers,
  D036/D095/D097/D100/D101/D102/D103/D104) and `examples/rust_host.rs` is a
  standalone Rust `std` host using
  `octo_alloc`/`octo_free`/`octo_runtime_finish`.
  Native Rust ABI examples:
  `examples/rust_native_bridge/` + `examples/rust_native_interop.octo`, and
  `examples/rust_native_library.octo` + `examples/rust_native_host/` (Cargo
  host depending on the generated `examples/rust_native_crate/`, git-ignored).
  A first-party support crate, manifest discovery, richer ABI types
  (structs/enums/`Option`/`Result`, owned `Str` returns on the native ABI),
  and fallible error conventions remain deferred;
  the compiler does not invoke Cargo outside tests.

## 4. Pipeline

```text
source(s) + imports/prelude
  → lexer (INDENT/DEDENT, reject mixed tabs/spaces, source-tagged spans)
  → AST (per-file modules + direct import edges, D109)
  → name resolution + type checking (per-module visible scopes, contracts, invariants, tests, asserts)
  → canonical per-module source interfaces + fingerprints (D129, validation only)
  → monomorphization of generic functions, members, and struct/enum instances (D111/D122/D123/D126)
  → typed HIR (concrete)
  → ownership/borrow checking
  → owner lowering (moves, temporaries, explicit drops, runtime Check stmts)
  → structured MIR
  → LLVM IR text (whole-program, or one IR text per module for native executables, D110)
  → clang-19 (single object or per-module objects + link)
  → executable
```

- M3 keeps the structured MIR from M2 and lowers contracts, loop invariants,
  and assertions into explicit `Check` statements consumed by both LLVM
  emission and the interpreter (D015). A separate CFG MIR was deferred past
  M3 as unnecessary for the prototype (D015); D130 adds a derived typed CFG
  analysis view over structured MIR (blocks and explicit edges for branches,
  joins, loops, matches, returns, break/continue, runtime checks, and trap
  sites) with validation, while structured MIR remains the executable form and
  the CFG has no codegen/interpreter consumer yet. D209 adds deterministic
  predecessor, dominator, immediate-dominator, dominance-frontier, and
  back-edge queries over reachable blocks (unreachable blocks have empty
  dominator sets), D210 adds block-boundary liveness (`live_in`/`live_out`
  per block) with match-arm bindings and loop variables as entry definitions,
  and D214 adds a move/drop-state dataflow analysis (`Empty`/`Full`/`Maybe`
  availability per local and block, with explicit move/drop/match-binding
  transitions), without changing execution. D377 factors these analyses onto
  a deterministic generic fixed-point dataflow module (`dataflow.rs`) with
  forward/backward direction, seed and whole-graph boundary states,
  per-node/per-edge transfer functions preserving duplicate-edge indices, and
  a `Lattice` join trait. D454 adds a `MustSet` meet-semilattice whose join
  is intersection over an implicit universal set, a reusable
  `dominators(successors, entry)` query (entry dominates only itself,
  unreachable nodes empty, out-of-range successors/entry ignored), and a
  monotone `iterate(initial, transfer)` fixed-point helper; `Cfg::dominators`,
  the machine-IR verifier dominators, and the borrow checker's
  while/for/for-list loop fixed points all use the shared framework with
  unchanged results, diagnostics, and output. D377 also extracts shared type-layout and `FnAbi`
  descriptors from the owned backend into `layout.rs` (qword payload/struct/
  tuple/enum layouts, list shapes/strides, affine predicates, return
  direct-vs-sret classification) and adds a bounded deterministic obligation
  engine in `obligation.rs` for future trait/coherence/shareability/capture
  queries. Proof-lite consumes typed HIR through a separate `prove` stage; it
  does not alter MIR. Legality and plan analyses are exposed as driver-owned
  memoized queries (`query::AnalysisQueries`, D402) keyed canonically by query
  kind, target/profile, and a deterministic digest of checked program
  declarations/functions; repeated queries hit the session cache and proof
  evidence is cached per proof-report digest, without changing default IR or
  codegen. D407 centralizes declared vector/parallel facts in
  `target.rs::TargetProfile::facts()` (SIMD bits, vector/scalar backends,
  native pthreads max workers 8 vs wasm sequential 1, context support, debug
  info) and gives every plan recipe an emitter alongside its cost estimator:
  `llvm-vector`, `interpreter-lanes`, and the native owned `scalar-form` for
  vector candidates, plus `native-pthreads`, `sequential-parallel`, and
  `wasm-sequential` for `parallel_map`, with deterministic `emit=` fragments
  tied to actual lowering types/symbols; plans still choose no alternative and
  derive no thresholds. A named MIR pass framework (`pass.rs`, D403) provides an explicit
  ordered pass list, validate-after-pass through the single verifier-minted
  opaque `VerifiedProgram` token (no bypass constructor or flag), a
  `PassContext` carrying only proof-lite-minted `ProvedCheckFacts`, and
  deterministic before/after MIR/CFG/machine-IR dumps
  (`MACHINE_IR_VIEW_UNAVAILABLE` while the standalone S2 prototype has no
  canonical MIR lowering). D406 sets the repository opt-in order to
  `constant-folding`, `dead-code-elimination`, then
  `proved-check-elimination`, operating on post-monomorphization MIR: safe
  checked scalar constant folding with conservative local propagation and
  boolean branch flattening that keeps trapping spans/operands intact, and
  fixed-point dead-code elimination limited to unread copy locals without
  drops and pure `Expr(Copy(_))` statements. `octo build`/`run`/`emit`
  accept an explicit ordered `--mir-passes <list>` opt-in with a stderr note;
  passes are never selected by the default pipeline, `--opt` behavior stays
  unchanged, and the machine-IR view remains the honest unavailable note.
  `octo-dev pass-dump <file>` renders canonical dumps and `--bless` is the
  only snapshot-bless path for `tests/pass/<case>/expected.dump` (D403).
  D408 adds repository-only single-file syntactic context queries:
  `octo-dev callers <file> <name>` lists call sites of a callable target
  (exact name, `Type.method`, trait-qualified in-file impl, or all in-file
  `*.method` suffix matches) and `octo-dev reaching-tests <file> <name>` lists
  declared tests that transitively call the target through the in-file
  syntactic call graph with the shortest deterministic path; neither query
  changes the compiler pipeline or adds a public CLI flag.
  Optimizer transactions (`optimizer.rs`, D404) are the only apply/validate/
  score/commit/revert surface: they begin from a verifier-minted
  `VerifiedProgram`, accept only named `MirPass` steps through
  `PassContext`, re-verify after each pass, record deterministic change-log
  spans, validate MIR/CFG/trap/drop/move/order invariants plus unchanged
  program/function identity and candidate-region isolation, re-run legality
  and proved-fact check-integrity checks, require a measured scoreboard with
  an explicit recorded threshold, and revert idempotently to the original
  verified snapshot on every failure or budget miss. Automatic transform
  selection remains `selection-disabled` and no default pipeline path selects
  a transaction (D404).
- Package manifest (D033): `octo.toml` in the current directory supplies
  `[package] name = "<name>"` and `entry = "<path>"`. When `<file>` is omitted,
  `check`/`build`/`run`/`trace`/`test`/`prove`/`emit` (and `fmt`, D034) use
  `entry`; explicit files ignore the manifest. With a manifest, `build` default outputs use
  `name` (`<name>`, `lib<name>.a`, `<name>.wasm`) and `--rust-crate` uses it
  as the package stem; explicit `-o` wins, and file-based defaults are
  unchanged. The parser is dependency-free, accepts `#` comments and blank
  lines, supports only `name`/`entry` string keys (`\"`/`\\` escapes), and
  rejects unknown sections/keys, duplicates, malformed strings, invalid names,
  and missing fields with `error: octo.toml:<line>: ...` (exit 1). No
  dependencies/registry, workspaces, profiles, upward discovery, or
  manifest-driven object cache (multi-module native executables use the
  content-addressed module object cache from D110).
- Canonical formatter (D034): `octo fmt [--check] [<file>]` validates with the
  real lexer/parser, then emits a line-oriented canonical form: 4 spaces per
  lexer block depth, canonical token spacing (binary operators separated,
  unary `-` tight, `not` spaced, no spaces around `.`/`..`/index brackets,
  `, `/`: `), canonical string escapes, preserved comments (trailing with a
  two-space gap; standalone at their relative block depth), at most one blank
  line, and one trailing newline. Formatting preserves the token-kind stream
  and is idempotent. `--check` exits 1 without writing when the file would
  change; invalid sources print the normal diagnostic, exit 1, and are never
  rewritten. It formats one file (manifest `entry` when `<file>` is omitted),
  not its imports; wrapping/config/import traversal are deferred.
- `check` runs the front end/import loader, resolver, borrow checker, and
  lowering, and stops before codegen.
- `--emit=ast|hir|mir|ll` is the intended stage-emission surface. Only
  `--emit=ll` is implemented and advertised; other stages are rejected and
  not listed in `--help`.
- Diagnostics carry a stable code, a source span (including a source-table
  id), a primary message, and a short fix hint where the compiler knows one.
  The exact format and codes (`E0001`–`E0008`) are recorded in D004,
  D010–D012, and D014.
- The trace interpreter consumes the same MIR as native code and performs the
  same arithmetic and bounds runtime checks. Native execution is
  authoritative. Differential tests compare observable behavior: stdout, exit
  status, and failure kind/source location. The interpreter does not emulate
  the native leak counter; native oracle runs check leak freedom.

## 5. LLVM and toolchain

- Emit modern LLVM IR text with opaque pointers and a target triple. Compile
  and link by invoking Clang on the `.ll` file plus the runtime staticlib.
- Why textual IR instead of `inkwell`/`llvm-sys`:
  - no Rust crate/LLVM version lock;
  - IR is inspectable and snapshot-testable;
  - upgrading to a newer LLVM is a driver/flag change validated by the same
    IR tests;
  - faster prototype iteration and no C++ build dependency in Cargo.
- Pinned reference backend: `/usr/bin/clang-19` (LLVM 19.1.7 on the current
  host). `/usr/lib/llvm-19/bin` contains `clang`, `llc`, `opt`, and `wasm-ld`.
  Ubuntu's default `clang` on this host is 10 and is not used.
- Driver resolution order: `OCTO_CLANG`, then `clang-19`, then a clear
  error. A future LLVM version is selected through the same variable and must
  pass the IR test suite.
- Target/optimization profiles (D112): `crates/compiler/src/target.rs`
  centralizes target kind, optimization level, and CPU profile. Defaults are
  unchanged: native `build`/`run` uses `-O0 -g`, freestanding wasm uses `-O0`
  plus `-nostdlib`, and no CPU-specific flags are passed. `build`/`run` accept
  opt-in `--opt <0|1|2|3|s|z>` (non-default levels use `-O<n>` without `-g`)
  and `--cpu <generic|native|x86-64-v2|x86-64-v3|x86-64-v4|wasm-simd128>`;
  CPU choices are validated per target and render `-march=...` on native or
  `-msimd128` on wasm. Compile flags are part of every native executable,
  module object, static-library, and wasm-library cache key, so profiles are
  cache-isolated. Optimized wasm
  builds compile IR to an object with the selected flags and link at `-O0` to
  avoid the host Clang driver's external old `wasm-opt` post-link step; the
  default `-O0` wasm path is a single invocation. D378 extends `--opt`/`--cpu`
  profiles to the owned x86-64 backend for native `build`/`run`/`--library`/
  `--rust-crate`/`--link`: profile flags are forwarded to the external Clang
  assembler/linker and participate in owned executable and library cache keys,
  while owned code generation itself remains baseline x86-64. D379 replaces
  the owned backend's fixed 34-qword layout/scratch ceiling with checked
  per-type layout widths up to the signed 32-bit frame displacement limit and
  per-function scratch-block widths sized by the widest value staged by that
  function; internal function and call signatures pass arguments beyond the
  six SysV GP slots on 16-byte-aligned caller stack slots read at
  `[rbp + 16 + 8*slot]`, while C/Rust wrapper signature budgets stayed
  unchanged until D393. D393 replaces the C export/extern six-GP-slot wrapper
  limit with the shared SysV argument placement planner (`abi.rs`): scalar
  arguments beyond the six GP slots and memory aggregates use aligned stack
  slots, two-slot aggregates spill whole to the stack (`byval` on LLVM, inline
  words on owned), and the pinned Rust ABI profile keeps its six-slot limit.
  D381 extends owned place-chain validation to nested list-index
  and nested vector-lane bases for assignment, compound assignment, and swaps,
  validating every nested index operand and element type recursively while
  reusing the existing recursive place-address lowering. No LTO/PGO or
  environment-variable profile overrides are implemented.
- Warm native executable cache (D030): native `build`/`run` without `--link`
  look up a content-addressed executable keyed by a 128-bit local digest over
  the cache format version, emitted textual IR, resolved Clang path and
  `--version` output, runtime identity (build-time digest of the embedded
  runtime, or a content digest for an external `OCTO_RUNTIME`), and compile
  flags. Entries are written atomically under `$XDG_CACHE_HOME/octo` (or
  `$HOME/.cache/octo`; `OCTO_CACHE_DIR` override, empty value is an error;
  `OCTO_CACHE=0`/`off`/`false` disables). `build` copies the cached
  executable to `-o`; `run` executes it directly on a hit. `--link` builds
  bypass the cache (D030/D110). The cache is host-local build hygiene, not a
  semantic optimization: the executable is byte-identical to the one the same
  Clang/runtime/flags would produce. `octo check` and IR emission are already
  ~1 ms; only Clang invocation is cached.
- Library artifact cache (D134): native static-library builds
  (`--library`, and the archive compiled for `--rust-crate`) content-address
  the archive as `lib-<digest>` keyed by the library cache format, emitted
  library-mode IR, resolved Clang path and `--version`, resolved `ar` path and
  `--version`, and compile flags. Freestanding wasm library builds
  (`--library --target wasm32-unknown-unknown`) content-address the module as
  `wasm-<digest>` keyed by the wasm cache format, target triple, emitted
  library-mode IR, Clang path/version, embedded wasm runtime digest, compile
  flags, and runtime export symbols; multi-module freestanding wasm libraries
  use scoped per-module wasm objects (`wobj-<digest>` plus validated
  `iface-<key>`) and a `wasm-<digest>` module keyed by those object keys
  (D220); multi-module generated Rust crate archives also use the native
  scoped module-object/`lib-` cache path while the crate files still generate
  from the whole program (D221). These use the D030 cache root/controls,
  write entries atomically, copy the cached artifact to `-o` on a hit, and
  bypass the cache under `OCTO_CACHE=0`/`off`/`false`; `--link` remains
  rejected for library builds.
- Module object cache and separate compilation (D110): native executable
  `build`/`run` for a program with more than one code-bearing module emits one
  scoped LLVM IR text per module (`emit_module`/`emit_modules`): each defines
  its own functions/export wrappers and internal drop/clone helpers plus
  private constants, declares the stable symbols of functions owned by other
  modules, and emits `@main` only in the entry module. Module objects compile
  with `clang -O0 -g -c` and cache as `obj-<digest>` keyed by the module
  object cache format, module IR, semantic cache identity (the module's
  interface fingerprint plus its sorted direct-import fingerprints and
  ordered dependency-trace closure, D135/D395), Clang path/version, and
  compile flags; each cached module object also persists a canonical
  `iface-<key>` interface artifact validated through `InterfaceArtifact::parse`
  (embedded `ModuleInterface::parse`, digest, and ordered imported-interface
  closure trace) on cache hits, and missing/corrupted/digest-invalid/
  closure-mismatched artifacts force recompilation of only that module object
  (D218, D395). Multi-module native
  static libraries (`build --library`) use the same scoped per-module path
  (`emit_library_module`/`emit_library_modules`): each module object compiles
  with `-fPIC` and caches as `lobj-<digest>` plus validated `iface-<key>`,
  while only user functions called from another module keep external linkage
  (helpers and other user functions stay internal and export wrappers stay
  global), and the archive caches as `lib-<digest>` keyed by the module
  library cache format, ordered module names and module-object cache keys,
  Clang/`ar` path/version, and profile flags; cross-module references resolve
  inside the archive and archive members are `module-<index>.o` in stable
  program order (D219). Multi-module freestanding wasm32 libraries follow the
  same scoped-object/interface path (`emit_wasm_library_module`/
  `emit_wasm_library_modules`): only the defining module emits each
  `export "C"` wrapper and anchors it in `@llvm.used`, objects are compiled
  with `--target=wasm32-unknown-unknown`, cached as `wobj-<digest>` with
  validated `iface-<key>`, and linked with the embedded runtime into a
  `wasm-<digest>` cache entry (D220); multi-module `--rust-crate` builds reuse
  the scoped native library module-object/`lib-` path for the generated
  archive while single-module crates keep whole-program IR (D221).
  Single-module libraries, `emit`, and single-module generated Rust crates
  keep the whole-program path. Multi-module executables cache as
  `exe-<digest>` keyed by ordered `(module name, IR, semantic identity)`
  triples, Clang path/version, runtime identity, and compile flags, using the
  D030 cache root/controls; a changed module recompiles only its own object
  and relinks against cached unchanged-module objects, while a changed public
  interface also invalidates direct importers even when their IR is
  unchanged. `--link` builds bypass both caches per D030 and compile fresh
  objects before linking. Under `OCTO_BACKEND=owned`, multi-module native
  executable and library builds follow the same scoped-module path with owned
  x86-64 assembly (D380): each module is emitted in stable program order with
  shared semantic cache identity and canonical interface text, only
  cross-module-called user function symbols are `.globl` (export wrappers
  remain global and other user code stays local), `main` is emitted only by
  the entry module in executable mode, owned module objects cache as
  `oobj-`/`olobj-` with validated `iface-<key>` artifacts and profile flags in
  their keys, module executables and libraries cache as `oexe-`/`olib-` with
  backend-tagged keys, and linked owned builds bypass the module caches;
  single-module owned programs keep the whole-program assembly path.
  Single-module programs, `emit`, wasm32, and
  generated Rust crates keep the whole-program path (D134 caches the
  whole-artifact libraries, wasm modules, and crate archives; D219 moves
  multi-module native static libraries onto separate-compilation module
  objects and cached archives, and D221 does the same for multi-module
  `--rust-crate` archives).
- Rust interop linking extends the driver with user `--link <library>` entries:
  the emitted `.ll` object is linked with the user libraries followed by the
  octo runtime archive. Shared libraries (`.so`) are canonicalized and get
  `-Wl,--export-dynamic` plus an rpath for their directory (D018).
- First target: Linux x86-64 GNU only. M0 emits the host Clang triple
  `x86_64-pc-linux-gnu` (conceptually the same target as
  `x86_64-unknown-linux-gnu`) to avoid `-Woverride-module`; see D003.
- Freestanding WASM target (D029): `build --library --target
  wasm32-unknown-unknown` (alias `wasm32`) emits the same textual IR with
  `target triple = "wasm32-unknown-unknown"` (no hardcoded datalayout; Clang
  supplies its pinned target layout) and, by default, compiles it through
  `clang-19 --target=wasm32-unknown-unknown -O0 -nostdlib`, which drives
  `wasm-ld` (`-Wl,--no-entry -Wl,--export-memory` plus explicit runtime
  exports). D112 opt-in `--opt`/`--cpu wasm-simd128` profiles are documented
  in §5. The
  module is zero-import: `export "C"` wrappers carry
  `"wasm-export-name"="<name>"` and are anchored in `@llvm.used`; runtime
  exports are `octo_alloc`, `octo_free`, and `octo_runtime_finish`. Extern
  declarations, `export "Rust"`, and export-free modules are rejected for this
  target. The wasm runtime (`crates/runtime/src/wasm.rs`, `#![no_std]`) is
  compiled by `build.rs` with `rustc --target wasm32-unknown-unknown -C
  panic=abort` into an embedded object: a bump heap from `@__heap_base` grown
  with `memory.grow`, live-allocation leak accounting, and `unreachable` traps.
  `octo_print*` traps (no stdout) and `octo_abort` traps without a message;
  no WASI, standalone wasm executable, host imports, or JS glue is provided.
- Debugging/observability contract (D409): runtime failures and contract
  checks use one interned source-located message format
  `<source>:<line>:<col>: runtime error: <description>` from `trap.rs`,
  emitted identically by the interpreter, LLVM, and owned x86-64 artifacts;
  symbol tables come from the toolchain/linker. DWARF line tables, `.loc`
  records, local/struct debug info, and build-id artifacts are not required
  before an S6 flip decision and remain deferred; `octo trace` stays
  interpreter-only meanwhile.
- M2/M3 IR shape: `%T.Str = { ptr, i64, i1 }`; `%T.L_<key>` for lists,
  `%T.S_<name>` for structs, `%T.E_<name>` plus `%T.P_<key>_<variant>` for
  enums; non-Copy types get `@octo_drop_<key>`/`@octo_clone_<key>` helpers;
  hidden `%d<id>` drop flags (match scrutinees clear their flag after field
  ownership transfers to arm bindings, and borrow-view assignments store
  `false`, D322) and `%fl<loop_id>` loop counters; user functions
  are `@octo_fn_<name>` and `@main` calls the user main, runs
  `@octo_runtime_finish`, and returns 0 (D013). M3 adds check blocks that
  branch to `octo_abort` with interned contract/assert messages before
  continuing in a `check_ok` block (D015). Extern declarations add
  `%T.CStr = { ptr, i64 }` and C-ABI `declare`s only when externs are present;
  calls pass `Str` as `%T.CStr` views and `Bool` with `zeroext i1` (D017).
  `export "C"` functions add a global wrapper `@<name>` with the same C-ABI
  signature calling the internal `@octo_fn_<name>` and converting borrowed/
  owned `Str` views (D021). Library-mode IR omits `@main`, marks every octo
  function and drop/clone helper `internal`, and leaves only export wrappers
  and runtime C symbols visible (D022); scoped multi-module library IR
  (D219/D220) keeps functions actually called from another module external so
  the archive/module resolves cross-module references, while all other user
  functions and helpers stay `internal`, and scoped wasm library IR anchors
  only the module's own `export "C"` wrappers in `@llvm.used`. Native Rust ABI
  (`"Rust"`)
  declarations use `zeroext i1` for `Bool` and expand borrowed `Str` to two
  arguments `(ptr, i64)`; `export "Rust"` wrappers have that signature and
  construct a non-owned `%T.Str` from the borrowed view; Rust-only programs
  emit no `%T.CStr` (D026). Wasm32 library IR adds the `"wasm-export-name"`
  attribute and `@llvm.used` anchors to `export "C"` wrappers; the C ABI
  (`%T.CStr`, `i64`, `zeroext i1`) lowers through the wasm32 C ABI (`Str`
  params flatten to `(ptr i32, len i64)`, `Str` returns use a 16-byte sret
  out buffer) (D029).
- Post-M4 backend substrate (D107 direction, implemented in D108): the one
  textual LLVM backend stays driven by external Clang. `llvm_ir/ir.rs` models
  the emitted textual IR (module/type/function/block/instruction/value/
  linkage/attribute/constant forms) and owns printing; `llvm_ir.rs` keeps
  MIR-to-backend lowering and builds model values; `abi.rs` is the single
  C/Rust ABI classification path shared with the resolver; `llvm_version.rs`
  gates Clang/LLVM versions `[19.0.0, 24.0.0)` and required textual features
  in the driver. No LLVM C API binding, JIT, or second backend is added.
  D112 extends the typed IR model with vector types (`<N x T>`), additional
  integer/vector binary ops, and `extractelement`/`insertelement` lane
  instructions as the SIMD foundation; D114 lowers the language
  `Vector[Int|Bool, N]` surface to `<N x i64>`/`<N x i1>` through those
  primitives (dynamic i32 lane indices, vector-condition `select`, and
  `trunc` are small model extensions), uses checked
  `@llvm.{sadd,ssub,smul}.with.overflow` intrinsics declared only when a
  module uses them, and leaves all pre-D114 default IR snapshots unchanged.
- Structured parallelism (D115/D121): native LLVM lowers `parallel_map` to a
  range-checked `@octo_parallel_map(ptr @<worker_symbol>, i64 count) -> ptr`
  call (or `@octo_parallel_map_ctx(ptr, i64 count, i64 context) -> ptr` for
  the D121 context form) and builds the result `%T.L_Int { ptr, i64 }`; each
  declaration appears only in modules that use it, preserving earlier default
  IR snapshots. The wasm32 backend emits the same range check plus allocation
  and a sequential loop calling the worker symbol directly with one or two
  `i64` arguments (no function-pointer/runtime path, no new wasm imports). The runtime helper in `runtime_core.rs` uses libc
  `pthread_create`/`pthread_join`, an atomic index counter, bounded workers,
  an output spinlock, and `AcqRel`/`Acquire` allocation-counter ordering;
  native executable links add `-lpthread` after the runtime archive and
  linked-executable dynamic exports remain the D025 runtime ABI.
- Module symbol identity (D109): modules are separate scopes for `pub`
  top-level names, while user type names remain program-global. HIR/MIR
  `Function` carries `module` and `symbol`; entry-module functions keep
  `octo_fn_<name>` and non-entry functions use the stable length-prefixed
  `octo_fn_m<len>_<module>_<name>` form, with program-wide collision checks.
  `export` wrappers keep unmangled external names and call the internal
  symbol. Native executables with multiple code-bearing modules compile one
  IR/object per module, cross-declare other modules' stable function
  symbols, and cache objects/executables separately (D110); single-module
  programs, `emit`, libraries, wasm32, and generated Rust crates keep the
  whole-program IR path (with whole-artifact caching for library, wasm, and
  generated crate archives in D134).

## 6. Bootstrap and runtime

- Compiler host: Rust 1.96.0, Cargo workspace, Rust 2024 edition. No Bazel.
- Crates:
  - `octo-compiler`: lexer, parser, resolver/types, HIR, borrow checker,
    owner lowering, MIR, LLVM IR text emitter, driver, interpreter.
  - `octo-cli`: the `octo` binary and subcommands.
  - `octo-runtime`: `#![no_std]` Rust staticlib, `panic = "abort"`, C ABI.
- Runtime responsibilities:
  - `print`/stdout writing for `Str`, `Int`, and `Bool` (serialized by the
    runtime output lock so concurrent `parallel_map` worker lines do not
    interleave);
  - `Str` concatenation, byte-wise equality, and allocation-backed clone;
  - `octo_alloc`/`octo_free` for string and list buffers with atomic
    live-allocation counting, leak detection in `octo_runtime_finish`, and
    double-free/negative size guards;
  - `octo_parallel_map`/`octo_parallel_map_ctx` for native `parallel_map`
    (D115/D121): bounded pthread workers fill disjoint result slots, joined
    before returning the owning buffer; wasm32 does not use these helpers;
  - one shared `octo_*` implementation (`runtime_core.rs`) compiled as the
    full runtime (`lib.rs`, with panic handler and `rust_eh_personality` shim)
    for octo executables/cdylibs and as the host-compatible object (`host.rs`,
    without those two symbols) for Rust `std` hosts linking octo libraries
    (D022);
  - abort paths for overflow/division/bounds/contract failures with a
    source-location string (`octo_abort`);
  - process exit codes (0 success, nonzero failure).
- The runtime is linked by Clang as a static archive. Measured link command:
  `clang-19 -O0 -g <module.ll> <libocto_runtime.a> -o <out>` (D003). The
  runtime archive is compiled from `crates/runtime/src/lib.rs` by
  `crates/compiler/build.rs` and embedded in the compiler binary; the driver
  materializes it to a temporary file for the link, and `OCTO_RUNTIME`
  overrides the embedded archive. The full runtime defines a no-op
  `rust_eh_personality` shim so the toolchain's unwinding-built `core` objects
  link under `panic = "abort"`. The compiler also embeds
  `libocto_runtime_host.a` (no panic handler/`rust_eh_personality`), written
  by `octo runtime --host -o <path>` for Rust `std` hosts (D022). The
  freestanding wasm runtime object (`crates/runtime/src/wasm.rs`, embedded as
  `octo_runtime_wasm.o`) is linked with Clang/wasm-ld for
  `--target wasm32-unknown-unknown` modules (D029).
- Self-hosting is explicitly out of scope for the prototype. Port the runtime
  to the new language later only after the surface language is stable.
- Do not implement a Cranelift/JIT path. LLVM native compilation is fast
  enough at prototype scale, and the MIR interpreter covers fast tracing and
  testing.

## 7. Target repository layout

```text
.
  Cargo.toml                    # workspace
  rust-toolchain.toml           # 1.96.0
  scripts/ci.sh                 # fmt check + workspace tests per Clang (D035)
  .github/workflows/ci.yml      # Clang 19/20/23 matrix on Ubuntu 24.04
  crates/
    cli/
      src/main.rs               # octo binary: check|build|run|trace|test|prove|emit|fmt|runtime
      src/manifest.rs           # dependency-free octo.toml parser (D033)
      tests/m0.rs               # file-based run/ui/IR harness + CLI checks
      tests/cache.rs            # warm executable cache hit/miss/env/bypass tests
      tests/modules.rs          # separate compilation module object cache tests (D110)
      tests/baseline.rs         # ignored timing harness (no assertions)
      tests/strip.rs            # --strip-checks IR/runtime/usage tests
      tests/manifest.rs         # octo.toml entry/default-output/error tests
      tests/fmt.rs              # formatter CLI + fixture token/idempotence sweep
      tests/oracle.rs           # interpreter vs native differential suite
      tests/trace.rs            # trace-mode golden tests
      tests/prove.rs            # proof-lite verdict golden tests
      tests/runner.rs           # deterministic `octo test` golden tests
      tests/interop.rs          # native octo -> Rust cdylib bridge/ABI tests
      tests/rust_to_octo.rs    # Rust std host + multi-library C-ABI tests
      tests/rust_native.rs      # native Rust ABI cdylib + generated-crate tests
      tests/wasm.rs             # freestanding wasm32 build/IR/host/usage tests
    compiler/
      build.rs                  # compiles + embeds native and wasm runtime objects
      src/
        lexer.rs  parser.rs  ast.rs  diag.rs
        resolve.rs  hir.rs  borrow.rs  lower.rs  mir.rs  trap.rs
        prove.rs  interp.rs  llvm_ir.rs  formatter.rs  driver.rs  rust_crate.rs  lib.rs
    runtime/
      src/lib.rs                # no_std staticlib: core + panic handler/shim
      src/host.rs               # host-compatible object (no panic handler)
      src/runtime_core.rs       # shared octo_* C ABI implementation
      src/wasm.rs               # freestanding wasm32 runtime (zero imports)
  examples/hello.octo
  examples/fib.octo
  examples/rust_interop.octo   # octo -> Rust cdylib example
  examples/rust_bridge/         # standalone Cargo cdylib ABI shim
  examples/rust_library.octo   # Rust -> octo exported C-ABI library example
  examples/rust_host.rs         # standalone Rust std host example
  examples/rust_native_library.octo  # export "Rust" native crate example
  examples/rust_native_host/    # Cargo host consuming generated native crate
  examples/rust_native_bridge/  # cdylib with #[no_mangle] Rust ABI functions
  examples/rust_native_interop.octo  # extern "Rust" example
  examples/wasm_library.octo   # freestanding wasm32 export example
  examples/wasm_host.mjs        # Node host for the wasm example
  tests/
    run/<name>/                 # input.octo, expected.stdout/exit[/stderr]
    ui/<name>/                  # input.octo, expected.stderr or expected.ll
    oracle/<name>/              # input.octo, expected.stdout/stderr/exit
    trace/<name>/               # input.octo, expected.stdout/stderr/exit
    interop/                    # linked Rust-bridge native golden
    rust_to_octo/              # Rust host fixtures + library IR snapshot
    rust_native/                # native Rust ABI fixtures + IR snapshots
    wasm/                       # wasm fixture, IR snapshot, Node host, rejects
  docs/
    decisions.md                # decision audit trail
    benchmarks.md               # dated baseline measurements + reproduce command
    ci-matrix.md                # Clang/LLVM matrix evidence + reproduce command
```

M3 implements data types, ownership, contracts, imports/prelude, the test
runner, and proof-lite through structured MIR, the trace interpreter, and
native LLVM. The post-M3 interop slice adds `extern "C":` declarations,
`--link`, and a Rust `cdylib` bridge example (D016–D020); the reverse slice
adds `export "C"`, library-mode static archives, a host-compatible runtime
archive, and a two-library Rust `std` host example (D021–D024). Still to arrive in
later milestones: CFG MIR, `types.rs` split, `lib/`, `tests/budget/`. The
generated IR is deterministic (fixed `source_filename`,
`x86_64-pc-linux-gnu` triple, stable temporary numbering, embedded source
path in trap strings) and snapshotted exactly.

## 8. Non-goals for the prototype

- Python compatibility, `.py` files, shared object semantics, `eval`, dynamic
  typing.
- Exceptions, stack unwinding, GC.
- Surface lifetime syntax, escaping references, full Rust borrow checking.
- Proof assistant, dependent types, verified backend, x86 model.
- Bazel, multiple compilers, a JIT, or a C99/AOT fallback path.
- Self-hosting the compiler or runtime early.
- Async, macros, rich stdlib, package registry, formatter reflow/config
  polish, general C FFI beyond the narrow Rust/C-ABI and pinned native Rust ABI bridge
  in §3.5; pure compile-time constants are implemented in D113, while
  higher language-level meta-programming (macros, `comptime` beyond pure
  constants, reflection, derives, syntax extensions) is a gated future
  direction with no syntax/evaluator until a new decision (D107);
  dynamic dispatch/trait objects/dictionaries, operator traits, blanket or
  overlapping trait impls, trait generics/associated types, generic
  ABI/export signatures, and generic tuples, pattern/const generics remain
  deferred (D106, D126, D127, D391, D392); closures,
  overloadable built-in types, reverse unary operator methods,
  vector-lane targets for overloaded compound operators,
  and custom-index projections or compound/swap/parallel targets (D204
  implements bounded structural tuples and numeric field access, D206 adds
  parenthesized tuple destructuring statements, D207 adds tuple match
  patterns with matrix reachability/exhaustiveness, D211 adds structural
  tuple equality/inequality, D212 adds integer-tuple ordering, D217 adds
  guarded tuple match arms, D383 adds tuple or-patterns and the standalone
  pattern matrix, D384 adds enum match guards and tuple parameter patterns,
  and D385 adds enum or-patterns and records that custom-index projections/
  compound/swap/parallel targets stay rejected). Tuple `ref` elements,
  reference patterns, and mixed enum/tuple nested patterns remain deferred.
  Language-level floats,
  tensors, threads/parallel runtime APIs beyond D115's structured
  `parallel_map`, shared mutable state/atomics, and GPU/AI features remain out
  of scope for the prototype; D112 establishes a staged acceleration direction
  with opt-in target/optimization profiles and typed SIMD IR primitives,
  D114 implements fixed-width `Vector[Int|Bool, N]` SIMD vectors, D115 adds
  the structured no-shared-state `parallel_map` builtin with synchronized
  runtime output/allocation, D116/D117 add vector lane indexing and lane
  assignment places, D118 adds vector length and min/max reductions, D119 adds
  synchronized vector printing, D120 adds lane-wise vector min/max and
  `reverse()` swizzles, D121 adds an immutable context argument to
  `parallel_map` workers, and later execution-parallelism extensions and
  GPU/Burn-style tracks require their own decisions. WASI,
  standalone
  wasm executables/`@main`/stdout, host
  imports or wasm-bindgen-style JS glue, multi-value/LTO/size tuning, language
  SIMD, and the native Rust ABI on wasm are deferred beyond the freestanding
  wasm32 library slice (D029); the compile-time `--cpu wasm-simd128` profile
  flag is available from D112. Manifest-driven Cargo automation, a first-party ABI
  crate, callbacks/threads, fallible error conventions, and richer ABI types
  (beyond C-ABI lists of `Int`/`Bool`/`Str`, recursively nested lists, scalar
  `Option[Int]`/`Option[Bool]`, affine `Option[Str]`, affine
  `Option[List[T]]`, scalar `Result[ok, err]` over `Int`/`Bool` payloads,
  affine `Result[Str, Str]`, affine enum list elements including nested
  affine enum leaves, and `Option[List[...]]` list elements from
  D036/D095/D097/D100/D101/D102/D103/D104/D321/D323/D324/D325/D326,
  direct nested scalar `Option[Option[Int]]`/`Option[Option[Bool]]` from
  D327, their list rows from D328, depth-two-through-sixty-three scalar nested
  options and rows from D363–D365, owned/LLVM Bool-payload normalization
  parity from D329, C-ABI lists of scalar-payload user-enum elements from
  D343, standalone scalar-payload user-enum values from D344, C-ABI lists of
  affine-payload user-enum elements from D346, standalone affine-payload
  user-enum values from D347, affine-payload user-enum `Option`/`Result`
  values and list rows from D429, nested enum-shaped `Option`/`Result`
  compositions over plain scalars and scalar/affine user enums from D432,
  nested enum-shaped `Option`/`Result` compositions over direct
  `Str`/`Option[Str]` sides from D452,
  nested enum-shaped `Option`/`Result` compositions over direct `Str` sides
  in generic `Result` pairs and depth-two-through-sixty-three affine `Str`
  option-chain sides from D453,
  nested enum-shaped `Option`/`Result` compositions over `Option[List[T]]`
  composite sides over C-ABI-safe list elements from D455,
  nested enum-shaped `Option`/`Result` compositions over bare `List[T]`
  composite sides over C-ABI-safe list elements from D456,
  nested enum-shaped `Option`/`Result` compositions over scalar/affine user
  structs, structural tuples, and fixed-width scalar vectors from D433/D434,
  scalar user structs with nested scalar user struct, scalar structural tuple,
  fixed-width scalar vector, or scalar-payload user enum fields from
  D435/D447,
  scalar user enums with nested scalar user struct, scalar structural tuple,
  fixed-width scalar vector, or scalar-payload user enum variant fields from
  D436/D447,
  affine user enums with nested scalar user struct, scalar structural tuple,
  fixed-width scalar vector, affine structural tuple, nested affine user
  struct, nested affine-payload user enum, or scalar-payload user enum and
  `Str` variant fields from D437/D441/D442/D444,
  affine user structs with nested scalar user struct, scalar structural tuple,
  or fixed-width scalar vector and `Str` fields from D438,
  affine user structs with nested affine structural tuple and `Str` leaves
  from D440,
  affine user structs and affine-payload user enums with nested affine user
  struct or affine-payload user enum fields and `Str` leaves from D442,
  scalar-payload user enum fields in affine user structs and affine-payload
  user enums from D444,
  affine structural tuples with nested scalar user struct, scalar structural
  tuple, or fixed-width scalar vector and `Str` elements from D439,
  affine structural tuples with nested affine user struct or affine-payload
  user enum and `Str` elements from D443,
  affine structural tuples with scalar-payload user enum elements from D444,
  scalar structural tuples with fixed-width scalar vector elements from D445,
  scalar structural tuples with scalar user struct elements from D446,
  scalar structural tuples with scalar-payload user enum elements from D447,
  standalone mixed scalar/`Str` `Result` values
  from D359, their C-ABI list rows from D360, standalone enum-shaped
  `Option`/`Result` values over built-in scalar `Option`/`Result` payloads
  from D361, their C-ABI list rows from D362, depth-three and deeper scalar
  options and rows from D363–D365, standalone
  `Option[Result[Int|Bool, Str]]`/`Option[Result[Str, Int|Bool]]` values and
  their C-ABI list rows from D366, standalone `Option[Result[Str, Str]]`
  values and their C-ABI list rows from D367, standalone `Option[Option[Str]]`
  values and their C-ABI list rows from D368, standalone
  `Option[Option[Option[Str]]]` values and their C-ABI list rows from D369,
  standalone `Option[Option[Option[Option[Str]]]]` values and their C-ABI
  list rows from D370, direct nested affine `Str` option chains of depths
  two through sixty-three and their C-ABI list rows from D371/D422, and
  `Result[Option[Str], Option[Str]]`, `Result[Option[Str], Str]`, and
  `Result[Str, Option[Str]]` values and their C-ABI list rows from D372/D373,
  `Option[Result[Option[Str], Option[Str]]]`,
  `Option[Result[Option[Str], Str]]`, and
  `Option[Result[Str, Option[Str]]]` values and their C-ABI list rows from
  D374, `Option[Option[Result[Str, Str]]]`,
  `Option[Option[Result[Int, Str]]]`,
  `Option[Option[Result[Option[Str], Str]]]`,
  `Option[Result[Option[Str], Int]]`, and
  `Option[Result[Result[Int, Str], Result[Int, Str]]]` values and their
  C-ABI list rows from D452,
  `Option[Result[Option[Option[Str]], Str]]`,
  `Result[Option[Option[Str]], Option[Option[Str]]]`,
  `Option[Option[Result[Option[Option[Option[Str]]], Int]]]`,
  `Result[Shape, Str]`, `Result[Rec, Str]`, `Result[Str, Rec]`, and
  `Result[Vector[Int, 4], Str]` values and their C-ABI list rows from D453,
  `Result[Option[List[Int]], Str]`, `Option[Result[Option[List[Int]], Str]]`,
  `Result[Option[Str], Option[List[Int]]]`, `Option[Option[List[Int]]]`, and
  `Result[Option[List[Str]], Option[List[Str]]]` values and their C-ABI list
  rows from D455,
  `Result[List[Int], Str]`, `Result[List[Str], List[Int]]`,
  `Option[Result[List[Int], Str]]`, `Result[Option[Str], List[Int]]`, and
  `Option[Result[List[Str], Option[List[Int]]]]` values and their C-ABI list
  rows from D456,
  aggregates, affine nested options deeper than depth sixty-three, nested
  options beyond depth sixty-three, or owned
  `Str` returns on the native Rust ABI) are
  deferred
  (D020, D024, D026–D028, D036, D095, D097, D100, D101, D102, D103, D104).

## 9. Open design directions

This document specifies current semantics, ABI, pipeline, and non-goals only.
Features not specified here have no authorized semantics: open directions
(traits/bounds and remaining generic ABI/export extensions, higher meta-programming levels,
wider execution parallelism and GPU tracks, further module/object separation,
and other deferred items) have research-backed staging and acceptance
criteria in [docs/forward-design.md](forward-design.md) and a forward roadmap
in [docs/plan.md](plan.md); they become design semantics only when a new
decision is recorded in [docs/decisions.md](decisions.md). This section
intentionally does not duplicate the directions, roadmap, or decision
history.
