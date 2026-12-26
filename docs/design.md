# Design: snake (working name)

Status: M0–M3, bidirectional Rust-interop slices (C ABI and pinned native
Rust ABI, including a generated native Rust crate), freestanding wasm32,
M4 packaging/polish, struct and enum methods, associated functions, place
assignment, compound assignment, swap statements, multi-target parallel
assignment, operator overloading, reverse operator dispatch, automatic `!=`,
in-place compound-assignment operator methods, compound-assignment binary
fallback, named modules with explicit `pub` visibility and stable symbol
mangling, and generic functions with monomorphization implemented
(2026-12-26). This
document is normative for the prototype; decisions that settle open questions
are recorded in `docs/decisions.md` and summarized in `docs/handover.md`.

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

- Working file extension: `.snake` (placeholder).
- Blank lines and comments are not significant to layout; indentation creates
  `INDENT`/`DEDENT` tokens. Mixed tabs and spaces in one block are rejected
  with a dedicated diagnostic.
- Function signatures require parameter annotations (`name: Type`); the return
  annotation is optional and defaults to `None`. `main` takes no parameters and
  returns `None`; calling `main` from a program is rejected (D007).
- Top-level declarations (`def`, `export "C" def`, `extern "C":`,
  `struct`, `enum`, `const`) may appear in any order. `export "C" def name(...):`
  defines a normal function plus a C-ABI export wrapper for Rust callers
  (D021). `struct Name:` has indented `field: Type` lines; `enum Name:` has indented
  variants `Name` or `Name(Type, ...)`. Structs are constructed positionally;
  user enum variants are qualified (`Shape.Line(1, 2)`).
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
  (`E0007`). Matching an affine scrutinee moves it.
- Functions may begin with `requires`/`ensures` clauses before executable
  statements; `result` is available in `ensures` only for `Int` and `Bool`
  return types (D014). Loops may begin with `invariant` clauses before their
  body statements. `assert expr` is a statement. Top-level `test "name":`
  blocks declare tests (D014).
- A file may start with `module <name>` (`E0001` if late); otherwise its
  module name is the file stem. `import "relative/path.snake"` loads another
  file relative to the importing file; `import prelude` loads the
  compiler-embedded module `prelude` (`pub def min`, `max`, `abs`), whose
  source is `crates/compiler/src/prelude.snake` embedded with `include_str!`
  (D113).
  `pub` marks top-level `def`/`struct`/`enum`/`const` declarations (including
  methods) as visible to direct importers; imports are not transitive, imported names
  colliding with local/extern/imported names are `E0008`, and private names
  are absent (`E0003`). User type names stay program-global, methods must be
  declared in their owner type's module, public declarations cannot expose
  private user types, and `main`/tests are entry-module-only (D109). Missing
  files, cycles, empty/absolute paths, duplicate/reserved module names, and
  other import errors are `E0008` (D014, D109).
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
  Forward overloaded calls stay eager ordinary calls; reverse boolean calls
  with a `Bool` left parameter (by value, `ref`, or `mut ref`) short-circuit
  (D084/D087): the Bool left value is evaluated once, `False and value`/
  `True or value` skip the right receiver and method call and return the
  decided Bool, otherwise the right receiver evaluates and `op_rand`/`op_ror`
  receives `[receiver, left]` (a temporary for value parameters, a
  call-scoped reference to the variable for `ref`/`mut ref`).
  Built-in Int/Bool/Str rules take precedence, binary
  operator methods take self plus one operand, unary methods take self only,
  and comparison plus boolean operator methods must return `Bool`. For a user
  struct/enum target, `+=`, `-=`,
  `*=`, `/=`, `%=` dispatch to in-place instance methods `op_iadd`,
  `op_isub`, `op_imul`, `op_idiv`, `op_imod` taking `self: mut ref T` plus
  one operand and returning `None`; those user-type compound targets must be
  variables, while built-in Int/Str compound rules stay non-overloadable
  (D046). When that in-place method is absent, D047 falls back to D044/D045
  binary operator dispatch for `x op y` and desugars to `x = x op y` when the
  binary method returns the target type. For non-user local targets (such as
  `Int`, `Bool`, `Str`, or `List[T]`) where the built-in compound rule does
  not apply, D079 also falls back to a matching reverse binary method on a
  user RHS type (`op_radd`/`op_rsub`/`op_rmul`/`op_rdiv`/`op_rmod`) and
  desugars to `target = target op value` when that method returns the target
  type; field/list-element targets remain rejected for this fallback. A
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
  left-to-right with ordinary drop/move semantics. Tuple/pattern
  destructuring, closures, traits, and dynamic dispatch are deferred beyond
  M3.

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
  uninferable. Generic structs/enums, generic operator methods, traits/bounds,
  and generic exports remain deferred; current status and forward-engineering
  guardrails are recorded in D106, and the post-M4 order is in D107.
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
  operations are `E0004`. Vectors are outside proof-lite (contracts involving
  vectors report `unknown`) and have no C or
  native Rust ABI mapping (`E0009` on ABI signatures). LLVM lowers them to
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
  shared mutable snake state, no captures, no `ref`/`mut ref` parameters, and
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
  with no captured/shared mutable snake values; runtime allocation tracking
  and output/abort writes are synchronized so worker allocations, drops, and
  print lines are safe across threads. Language-level atomics, shared mutable
  state, and thread handles remain absent.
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
  `@snake_fn_Type.method`); associated functions (D041) desugar to ordinary
  function calls with no receiver (`Type.name` / `@snake_fn_Type.name`) and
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
  call `Type.op_i*(ref target, value)`, so they reuse the same lowering and
  borrow rules with a `mut ref` receiver and a `None` return. Missing in-place
  methods fall back to an ordinary binary operator call stored into the local
  target through HIR `Stmt::Assign` (D047), reusing all binary-operator
  dispatch, validation, lowering, and drop behavior.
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
  built-in compound assignment in the linear fragment. For a user
  struct/enum target, D046 instead dispatches
  `op_iadd`/`op_isub`/`op_imul`/`op_idiv`/`op_imod` with `self: mut ref T`
  returning `None`, mutating the target in place; the target must be a
  variable (field/list-element targets are rejected). If that method is
  missing, D047 tries forward/reverse binary operator dispatch for `x op y`
  and, when it returns `T`, assigns the result back to the local target using
  ordinary assignment drop/move rules; a mismatched result type is `E0004`,
  and if neither method exists the missing diagnostic is `E0004` with
  `T.op_iadd`, `T.op_add`, and `x = x + value` hints. Trace shows the call
  followed by the assignment, and proof-lite reports `unknown`.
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
- No GC. Drop of owned values is deterministic at scope exit in reverse
  declaration order, including early `return`, `break`, and `continue`; match
  bindings drop at arm exit; moved-from locals do not drop again; value
  parameters drop at function exit; `ref` parameters are not dropped.
  Temporaries are hidden locals dropped with their enclosing scope unless
  moved out. There are no user-defined destructors in the prototype.
- `Str` is `{ ptr, len, owned }`; literals are static and non-owning, while
  concatenation and `.clone()` allocate through the runtime and are owned.
  `List[T]` owns a runtime-allocated buffer (including empty lists) and frees
  it on drop. Heap operations use `snake_alloc`/`snake_free`; the runtime
  counts live allocations and `snake_runtime_finish` aborts on a leak after a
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
  with truncation-toward-zero sign rules (D077),
  comparisons (including `Bool ==`/`!=`), `and`/`or`, and path conditions
  from `if`/`return`. `while`,
  range-`for`, and `for ... in list` loops are analyzed only with explicit
  invariants (entry and preservation obligations, invariant assumed at loop
  exit); range-`for` models once-evaluated bounds and the hidden iteration
  counter (D051), and `for ... in list` models list lengths with an arbitrary
  fresh `Int`/`Bool` element per iteration (D052). Pure list literals retain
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
  Modeled list/string lengths live in a tagged variable namespace with
  `len >= 0` enforced by the solver for parameter, fresh/havoc, and
  deterministic element/field lengths (D067/D068). On non-trapping
  executions, evaluating a constant-index read or write on a modeled list
  assumes `index + 1 <= len(list)` on the path (expression reads, place
  chains, branches, loops, `print` arguments, `assert`, and clause/invariant
  evaluation), with `and`/`or` right-operand bounds conditional on the left
  operand so short-circuited expressions add no assumption (D076). Symbolic
  indices, paths deeper than four steps, per-step indices `>= 256`, base
  indices `>= 4096`, out-of-range literal reads, and recursive/over-budget
  shapes stay out of fragment. `match` on modeled
  enum/`Option`/`Result` values executes a known variant's arm with modeled
  payload bindings, or splits unknown-variant matches into one path per arm
  with a discriminant equality condition and arbitrary fresh modeled payload
  bindings (D054); out-of-fragment scrutinees yield `unknown`. Struct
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
  the formula and `Unknown` at its depth/node limits (D099). Loops
  without invariants, calls, non-linear multiplication, variable or zero
  `/`/`%` divisors (D066/D077), unknown-content string equality beyond
  D082/D086/D088/D089/D090/D091/D092/D093/D094
  length/origin/congruence/cancellation/empty-literal reasoning, symbolic list
  indexing, and paths outside the D075 path bounds (or unmodeled out-of-range
  indices) are out of fragment and yield `unknown`; obligations beyond the
  solver's expansion/node limits or needing reasoning beyond single-row
  integer cuts also stay `unknown` (D077/D078).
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
  a rational model by back-substitution.
- `Int` arithmetic is modeled as mathematical integers. `proved` means the
  clause cannot evaluate to false on any non-trapping execution in the
  fragment; overflow traps remain separately enforced. `failed` means the
  solver found a satisfying counterexample model to the obligation under the
  path and `requires` assumptions.
- Runtime contract checks stay in the binary by default: proof verdicts never
  strip or alter lowered checks. The explicit `--strip-checks <proved|all>`
  switch (D032, on `build`/`run`/`emit`) can remove checks: `proved` removes
  only `ensures` checks whose proof-lite verdict is `proved` (matched by
  function and clause span), while `all` removes every lowered
  contract/invariant/assert `Check`; arithmetic-overflow, list-bounds, and
  leak traps always remain, and interpreter paths stay fully checked. The
  switch is never silent: it prints
  `note: --strip-checks=<mode> removed <N> runtime check(s)` to stderr even
  when `N` is 0.

### 3.5 Rust interop boundary

- **Direction and ABI:** two explicit ABI modes exist in both directions
  (D016, D021, D026).
  - **C ABI (stable recipe):** Rust exposes `#[unsafe(no_mangle)] pub extern
    "C"` wrappers; snake uses `extern "C":` and `export "C" def ...`.
  - **Native Rust ABI (pinned profile):** Rust exposes plain
    `#[unsafe(no_mangle)] pub fn` items (the Rust calling convention, no
    `#[repr(C)]` shim); snake uses `extern "Rust":` and `export "Rust" def
    ...`. Rust's native ABI is not a stable cross-compiler ABI, so this mode is
    pinned to the measured profile `rust-1.96.0-x86_64-unknown-linux-gnu`
    (rustc 1.96.0, x86-64 Linux). It is not claimed stable across rustc
    versions or targets; the C ABI remains the stable boundary and the only
    path for owned `Str` returns.
  No unwinding, exceptions, callbacks, or threads cross either boundary. Rust
  panics must abort (`panic = "abort"`), matching snake's no-unwinding model.
- **Snake -> Rust surface syntax:** top-level `extern "C":` / `extern
  "Rust":` blocks declare bodyless functions (`def rs_add(a: Int, b: Int) ->
  Int`). The symbol name is the declaration name verbatim; `main` and
  `snake_`-prefixed symbols are rejected. `E0009` covers unsupported ABIs
  (only `"C"` and `"Rust"` are accepted) and ABI-incompatible parameter/return
  types (D017, D026).
- **Rust -> snake surface syntax:** top-level `export "C" def name(params) ->
  Type:` and `export "Rust" def name(params) -> Type:` declare a normal snake
  function plus an ABI wrapper using the function name as the symbol (D021,
  D026). `main` and `snake_`-prefixed export names are rejected with `E0009`,
  as are reference parameters and non-ABI types; native Rust export names that
  are Rust keywords are also rejected. Export-only files receive a synthetic
  empty `main` for checking/executable mode; library artifacts omit `@main`.
- **Value mapping (D017, D021, D036, D095, D097, D100, D101, D102, D103, D104):** `Int` <-> `int64_t` / LLVM `i64`,
  `Bool` <-> C `bool` with `zeroext i1`, `None` return <-> `void`.
  - `Str` parameter in either direction is a borrowed `{ptr, len}` view
    (`%T.CStr`); the caller keeps ownership and the view is valid only for the
    call. In snake->Rust the snake owner is not moved; in Rust->snake the
    wrapper builds a non-owned snake `Str` so snake never frees the host's
    buffer.
  - `Str` return in either direction is caller-owned. A snake->Rust bridge
    must allocate it through `snake_alloc`; snake converts it to `%T.Str` with
    `owned = true` and releases it with `snake_free`. A Rust->snake wrapper
    returns an owned snake buffer directly and clones a non-owned one (for
    example a literal) with `snake_str_clone`; the Rust host must release every
    returned buffer with `snake_free` and may call `snake_runtime_finish` after
    freeing all returns to check for snake leaks.
  - `List[T]` over `Int`, `Bool`, `Str`, and recursively nested lists
    (D036/D095/D097) (C ABI only) maps to `%T.CList = { ptr, i64 }`, emitted
    only when used. `Int` elements are
    contiguous `i64`/`int64_t`; `Bool` elements are one byte each (`0`/`1`,
    LLVM `i1` in memory, Rust `u8`/C `_Bool`). Parameters and returns
    **transfer ownership** (matching snake's move semantics): a snake->Rust
    list argument moves the local and the bridge must release the buffer with
    `snake_free`; a bridge-returned list must be allocated with `snake_alloc`
    and snake frees it. A Rust->snake `export "C"` list parameter is taken
    into an owning snake list and freed by snake at scope exit (the host
    allocates non-empty buffers with `snake_alloc` and transfers ownership;
    empty lists may be `{null, 0}`); exported list returns are caller-owned
    and freed by the host with `snake_free`. The same wrappers apply to
    freestanding wasm32 C exports (flattened `(ptr, len)` params, 16-byte sret
    returns; JS hosts use the exported `snake_alloc`/`snake_free`).
  - `List[Str]` (D095) uses the same `%T.CList` container whose element array
    holds `%T.CStr { ptr, i64 }` entries. Ownership of the element array and of
    every string buffer transfers with the list: a snake->Rust argument moves
    the local, transfers owned string buffers, clones non-owned elements (for
    example literals or borrowed `Str` parameters) with `snake_str_clone`, and
    releases the internal `%T.Str` element array; a bridge-returned list must
    allocate the element array and each string buffer (empty strings included)
    with `snake_alloc`, and snake moves them into owning `%T.Str` elements
    while releasing the C element array; a Rust->snake `export "C"` parameter
    takes each CStr buffer into an owned snake element and releases the
    incoming C element array, so snake frees every string and the internal
    array at scope exit; exported returns are caller-owned, so the host frees
    every string buffer and the element array with `snake_free`. Empty input
    lists may be `{null, 0}`; wrappers allocate zero-size buffers through
    `snake_alloc`. On wasm32 the same layout applies with 32-bit pointers and
    `i64` lengths (16-byte CStr element stride).
  - Nested `List[List[...]]` levels (D097) use `%T.CList` elements in the outer
    element array, converted recursively: scalar-list buffers are transferred
    directly, `List[Str]` elements use the CStr conversion above, and nested
    list elements convert each inner `%T.CList` before the replaced outer
    internal array is freed (snake->Rust) or each incoming `%T.CList` is moved
    into an internal list before the incoming outer C array is freed
    (Rust->snake). Ownership transfers recursively—every element array and
    every string buffer is owned by the callee on transfer—so hosts release
    each nested array and string buffer with `snake_free`. Conversion loops
    use SSA `phi` indices and never allocate stack per call.
  - Scalar `Option[Int]` and `Option[Bool]` (D100, C ABI only) map to
    `%T.COption = type { i64, i64 }`, emitted only when used. Tag `0` is `Some`
    and tag `1` is `None`; the payload slot is `i64` (`Option[Int]`) or
    zero-extended `0`/`1` (`Option[Bool]`), and `0` for `None`. Scalar
    options are copy values, so both directions convert by extracting/inserting
    the internal option tag and payload without allocation or ownership
    transfer; non-zero incoming tags normalize to `None`. List elements do not
    include options, so `List[Option[...]]` remains rejected. The same
    wrappers apply to wasm32 C exports (two flattened `i64` parameters,
    16-byte sret return).
  - Affine `Option[Str]` (D101, C ABI only) maps to
    `%T.COptionStr = type { i64, %T.CStr }`, emitted only when used. Tag `0`
    is `Some` with a `%T.CStr { ptr, i64 }` payload and tag `1` is `None`.
    Ownership transfers in both directions: a snake->Rust argument moves the
    local, transfers an owned string buffer, or clones a non-owned string
    (literal/borrowed parameter) with `snake_str_clone`, and the bridge frees
    the buffer; a bridge-returned `Some` buffer becomes an owning snake
    string and `None` normalizes to `{null, 0}`; a Rust->snake export
    parameter transfers its buffer to snake (freed at scope exit) and an
    exported `Some` return is caller-owned, with non-owned strings cloned.
    Native SysV uses hidden `sret`/`byval` pointer parameters for the 24-byte
    aggregate; wasm32 uses flattened `(tag i64, ptr i32, len i64)` parameters
    and a 24-byte sret return with the CStr at offset 8.
  - Affine `Option[List[T]]` (D102, C ABI only) maps to
    `%T.COptionList = type { i64, %T.CList }`, emitted only when used. Tag `0`
    is `Some` with a `%T.CList` payload and tag `1` is `None`. `T` must be a
    supported list element type (`Int`/`Bool`/`Str` or recursively nested
    lists); list elements still never include options. Ownership transfers
    recursively through the list conversion in both directions: a
    snake->Rust argument moves the local and transfers/clones list buffers;
    a bridge-returned `Some` list moves into an owning snake list; a
    Rust->snake export parameter takes ownership; exported returns are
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
    normalize to `Err` and `Bool` payloads normalize to `i1`. List elements
    never include results, so `List[Result[...]]` and `Option[Result[...]]`
    remain rejected. Native SysV passes/returns the 16-byte aggregate
    directly; wasm32 uses flattened `(tag i64, payload i64)` parameters and a
    16-byte sret return.
  - Affine `Result[Str, Str]` (D104, C ABI only) maps to
    `%T.CResultStr = type { i64, %T.CStr }`, emitted only when used. Tag `0`
    is `Ok` with a `%T.CStr { ptr, i64 }` payload and tag `1` is `Err`.
    Ownership follows the D101 string-option model in both directions: a
    snake->Rust argument moves the local, transfers an owned buffer, or
    clones a non-owned string with `snake_str_clone`; a bridge-returned
    active buffer becomes an owning snake string and the inactive payload
    normalizes to an empty non-owned string; a Rust->snake export parameter
    transfers its buffer to snake; exported returns are caller-owned with
    non-owned strings cloned. Native SysV uses hidden `sret`/`byval` pointer
    parameters for the 24-byte aggregate; wasm32 uses flattened
    `(tag i64, ptr i32, len i64)` parameters and a 24-byte sret return with
    the CStr at offset 8.
  Structs, enums, mixed scalar/string or other non-scalar `Result` payloads,
  remaining non-scalar `Option` (nested options), and `ref`/`mut ref`
  parameters are not ABI-mapped in either ABI mode; the native Rust ABI still
  maps only `Int`, `Bool`, and borrowed `Str` parameters.
- **Native Rust ABI mapping (D026):** `Int` <-> Rust `i64`; `Bool` <-> Rust
  `bool` (`zeroext i1`); a borrowed `Str` parameter <-> Rust `&str`, lowered as
  two LLVM arguments `(ptr, i64)` in declarations, calls, and export wrappers
  (no `%T.CStr`); `Str` returns are rejected (`E0009`) because Rust `String`
  is allocator- and layout-bound; return/parameter types are otherwise limited
  to `Int`, `Bool`, and borrowed `Str`. Rust `#[repr(Rust)]` aggregates,
  enums, `Option`, `Result`, and `String` are deliberately out of this slice
  after measuring their ABI lowering (`ptr`/sret conventions) on the pinned
  compiler. Exported Rust ABI wrappers pass a non-owned snake `Str` for
  borrowed `&str` inputs; no allocation or ownership transfer occurs in this
  mode. Extern-call interpretation/proof boundaries are the same as for `"C"`.
- **Linking snake -> Rust (D018, D025):** `snake build`/`snake run` accept
  repeatable `--link <library>` arguments after the snake object and before
  the runtime. Rust `cdylib` shared libraries are the supported recipe for
  `std` crates; linking adds `--export-dynamic` plus a generated version
  script that exports only the ten snake runtime C ABI symbols (hiding snake
  internals, `rust_eh_personality`, and `core` symbols from the dynamic
  table) and an rpath so the library can call snake runtime symbols and the
  executable is relocatable across working directories. Normal Rust `std` staticlibs are not supported in that
  direction because their panic/unwind symbols collide with the snake runtime.
  The driver does not invoke Cargo automatically; users build the Rust artifact
  first (D020).
- **Linking Rust -> snake (D022–D023):** `snake build <file> --library [-o
  <path>]` emits library-mode IR (no `@main`; all snake functions and
  drop/clone helpers `internal`; string/trap constants `private`; only explicit
  `export` wrappers global) and archives the single snake object as a static
  archive (default `lib<stem>.a`). No runtime is bundled. `snake runtime
  --host -o <path>` writes the embedded host-compatible runtime archive built
  from the same `snake_*` implementation without the panic handler or
  `rust_eh_personality` shim. A Rust `std` host links snake library archives
  first and `libsnake_runtime_host.a` last, exactly once, so several snake
  libraries and the host's own panic/unwind runtime coexist without symbol
  clashes and share one leak counter. `--library` cannot be combined with
  `--link`; `snake emit --emit=ll --library` prints the exact library-mode IR.
- **Generated native Rust crate (D027):** `snake build <file> --rust-crate
  <dir>` (implies `--library`) writes a self-contained Rust package for the
  file's `export "Rust"` functions: `Cargo.toml` (package
  `snake_<sanitized-stem>`, `rust-version = "1.96"`, standalone
  `[workspace]`), `build.rs` linking the snake archive plus
  `libsnake_runtime_host.a` from `<dir>/lib/`, and `src/lib.rs` with an
  `unsafe extern "Rust"` block bound by `#[link_name]` to the unmangled snake
  symbols, public `#[inline] pub fn` wrappers over plain Rust types, and
  `pub const SNAKE_NATIVE_ABI = "rust-1.96.0-x86_64-unknown-linux-gnu"`. Rust
  consumers add it as a Cargo path dependency and call
  `snake_<stem>::name(...)` directly; no `extern "C"` or `#[repr(C)]` shim is
  generated. `--rust-crate` rejects `-o`/`--link` and fails clearly when there
  are no `export "Rust"` functions. The compiler writes files only and never
  invokes Cargo or discovers manifests.
- **Interpreter/proof boundary (D019):** native execution is authoritative.
  The MIR interpreter evaluates arguments and then reports a source-located
  `external function ... cannot be called by the interpreter; use native
  execution` error; `snake trace`/`snake test` do not simulate Rust calls.
  Extern calls are outside the proof-lite fragment, so clauses depending on
  them remain `unknown` (`tests/prove/extern_unknown`); all snake runtime
  checks continue to run. Exported snake functions remain ordinary functions
  for the interpreter and proof-lite.
- **Workflow (D020, D024, D028):** `examples/rust_bridge/` is a standalone
  Cargo `cdylib` example with a small `SnakeStr` ABI shim;
  `examples/rust_interop.snake` calls it via `--link`.
  `examples/rust_library.snake` exports C-ABI functions (including
  `List[Int]`/`List[Bool]`/`List[Str]`/nested-list transfers plus scalar
  `Option`, affine `Option[Str]`, affine `Option[List[T]]`, scalar `Result`,
  and affine `Result[Str, Str]` transfers,
  D036/D095/D097/D100/D101/D102/D103/D104) and `examples/rust_host.rs` is a
  standalone Rust `std` host using
  `snake_alloc`/`snake_free`/`snake_runtime_finish`.
  Native Rust ABI examples:
  `examples/rust_native_bridge/` + `examples/rust_native_interop.snake`, and
  `examples/rust_native_library.snake` + `examples/rust_native_host/` (Cargo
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
  → monomorphization of generic functions and members (D111/D122/D123)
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
  M3 as unnecessary for the prototype (D015). Proof-lite consumes typed HIR
  through a separate `prove` stage; it does not alter MIR.
- Package manifest (D033): `snake.toml` in the current directory supplies
  `[package] name = "<name>"` and `entry = "<path>"`. When `<file>` is omitted,
  `check`/`build`/`run`/`trace`/`test`/`prove`/`emit` (and `fmt`, D034) use
  `entry`; explicit files ignore the manifest. With a manifest, `build` default outputs use
  `name` (`<name>`, `lib<name>.a`, `<name>.wasm`) and `--rust-crate` uses it
  as the package stem; explicit `-o` wins, and file-based defaults are
  unchanged. The parser is dependency-free, accepts `#` comments and blank
  lines, supports only `name`/`entry` string keys (`\"`/`\\` escapes), and
  rejects unknown sections/keys, duplicates, malformed strings, invalid names,
  and missing fields with `error: snake.toml:<line>: ...` (exit 1). No
  dependencies/registry, workspaces, profiles, upward discovery, or
  manifest-driven object cache (multi-module native executables use the
  content-addressed module object cache from D110).
- Canonical formatter (D034): `snake fmt [--check] [<file>]` validates with the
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
- Driver resolution order: `SNAKE_CLANG`, then `clang-19`, then a clear
  error. A future LLVM version is selected through the same variable and must
  pass the IR test suite.
- Target/optimization profiles (D112): `crates/compiler/src/target.rs`
  centralizes target kind, optimization level, and CPU profile. Defaults are
  unchanged: native `build`/`run` uses `-O0 -g`, freestanding wasm uses `-O0`
  plus `-nostdlib`, and no CPU-specific flags are passed. `build`/`run` accept
  opt-in `--opt <0|1|2|3|s|z>` (non-default levels use `-O<n>` without `-g`)
  and `--cpu <generic|native|x86-64-v2|x86-64-v3|x86-64-v4|wasm-simd128>`;
  CPU choices are validated per target and render `-march=...` on native or
  `-msimd128` on wasm. Compile flags are part of every native executable and
  module object cache key, so profiles are cache-isolated. Optimized wasm
  builds compile IR to an object with the selected flags and link at `-O0` to
  avoid the host Clang driver's external old `wasm-opt` post-link step; the
  default `-O0` wasm path is a single invocation. No LTO/PGO or
  environment-variable profile overrides are implemented.
- Warm native executable cache (D030): native `build`/`run` without `--link`
  look up a content-addressed executable keyed by a 128-bit local digest over
  the cache format version, emitted textual IR, resolved Clang path and
  `--version` output, runtime identity (build-time digest of the embedded
  runtime, or a content digest for an external `SNAKE_RUNTIME`), and compile
  flags. Entries are written atomically under `$XDG_CACHE_HOME/snake` (or
  `$HOME/.cache/snake`; `SNAKE_CACHE_DIR` override, empty value is an error;
  `SNAKE_CACHE=0`/`off`/`false` disables). `build` copies the cached
  executable to `-o`; `run` executes it directly on a hit. `--link`, library,
  wasm, and `--rust-crate` builds bypass the cache. The cache is host-local
  build hygiene, not a semantic optimization: the executable is byte-identical
  to the one the same Clang/runtime/flags would produce. `snake check` and IR
  emission are already ~1 ms; only Clang invocation is cached.
- Module object cache and separate compilation (D110): native executable
  `build`/`run` for a program with more than one code-bearing module emits one
  scoped LLVM IR text per module (`emit_module`/`emit_modules`): each defines
  its own functions/export wrappers and internal drop/clone helpers plus
  private constants, declares the stable symbols of functions owned by other
  modules, and emits `@main` only in the entry module. Module objects compile
  with `clang -O0 -g -c` and cache as `obj-<digest>` keyed by the module
  object cache format, module IR, Clang path/version, and compile flags.
  Multi-module executables cache as `exe-<digest>` keyed by ordered
  `(module name, IR)` pairs, Clang path/version, runtime identity, and
  compile flags, using the D030 cache root/controls; a changed module
  recompiles only its own object and relinks against cached unchanged-module
  objects. `--link` builds bypass both caches per D030 and compile fresh
  objects before linking. Single-module programs, `emit`, libraries, wasm32,
  and generated Rust crates keep the whole-program path.
- Rust interop linking extends the driver with user `--link <library>` entries:
  the emitted `.ll` object is linked with the user libraries followed by the
  snake runtime archive. Shared libraries (`.so`) are canonicalized and get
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
  exports are `snake_alloc`, `snake_free`, and `snake_runtime_finish`. Extern
  declarations, `export "Rust"`, and export-free modules are rejected for this
  target. The wasm runtime (`crates/runtime/src/wasm.rs`, `#![no_std]`) is
  compiled by `build.rs` with `rustc --target wasm32-unknown-unknown -C
  panic=abort` into an embedded object: a bump heap from `@__heap_base` grown
  with `memory.grow`, live-allocation leak accounting, and `unreachable` traps.
  `snake_print*` traps (no stdout) and `snake_abort` traps without a message;
  no WASI, standalone wasm executable, host imports, or JS glue is provided.
- Debugging in M0–M3: source locations for runtime failures and contract
  checks are passed as constants by the compiler, so useful errors do not
  depend on DWARF. Rich DWARF line tables are a later milestone; the trace
  interpreter covers line-level tracing meanwhile.
- M2/M3 IR shape: `%T.Str = { ptr, i64, i1 }`; `%T.L_<key>` for lists,
  `%T.S_<name>` for structs, `%T.E_<name>` plus `%T.P_<key>_<variant>` for
  enums; non-Copy types get `@snake_drop_<key>`/`@snake_clone_<key>` helpers;
  hidden `%d<id>` drop flags and `%fl<loop_id>` loop counters; user functions
  are `@snake_fn_<name>` and `@main` calls the user main, runs
  `@snake_runtime_finish`, and returns 0 (D013). M3 adds check blocks that
  branch to `snake_abort` with interned contract/assert messages before
  continuing in a `check_ok` block (D015). Extern declarations add
  `%T.CStr = { ptr, i64 }` and C-ABI `declare`s only when externs are present;
  calls pass `Str` as `%T.CStr` views and `Bool` with `zeroext i1` (D017).
  `export "C"` functions add a global wrapper `@<name>` with the same C-ABI
  signature calling the internal `@snake_fn_<name>` and converting borrowed/
  owned `Str` views (D021). Library-mode IR omits `@main`, marks every snake
  function and drop/clone helper `internal`, and leaves only export wrappers
  and runtime C symbols visible (D022). Native Rust ABI (`"Rust"`)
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
  range-checked `@snake_parallel_map(ptr @<worker_symbol>, i64 count) -> ptr`
  call (or `@snake_parallel_map_ctx(ptr, i64 count, i64 context) -> ptr` for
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
  `snake_fn_<name>` and non-entry functions use the stable length-prefixed
  `snake_fn_m<len>_<module>_<name>` form, with program-wide collision checks.
  `export` wrappers keep unmangled external names and call the internal
  symbol. Native executables with multiple code-bearing modules compile one
  IR/object per module, cross-declare other modules' stable function
  symbols, and cache objects/executables separately (D110); single-module
  programs, `emit`, libraries, wasm32, and generated Rust crates keep the
  whole-program IR path.

## 6. Bootstrap and runtime

- Compiler host: Rust 1.96.0, Cargo workspace, Rust 2024 edition. No Bazel.
- Crates:
  - `snake-compiler`: lexer, parser, resolver/types, HIR, borrow checker,
    owner lowering, MIR, LLVM IR text emitter, driver, interpreter.
  - `snake-cli`: the `snake` binary and subcommands.
  - `snake-runtime`: `#![no_std]` Rust staticlib, `panic = "abort"`, C ABI.
- Runtime responsibilities:
  - `print`/stdout writing for `Str`, `Int`, and `Bool` (serialized by the
    runtime output lock so concurrent `parallel_map` worker lines do not
    interleave);
  - `Str` concatenation, byte-wise equality, and allocation-backed clone;
  - `snake_alloc`/`snake_free` for string and list buffers with atomic
    live-allocation counting, leak detection in `snake_runtime_finish`, and
    double-free/negative size guards;
  - `snake_parallel_map`/`snake_parallel_map_ctx` for native `parallel_map`
    (D115/D121): bounded pthread workers fill disjoint result slots, joined
    before returning the owning buffer; wasm32 does not use these helpers;
  - one shared `snake_*` implementation (`runtime_core.rs`) compiled as the
    full runtime (`lib.rs`, with panic handler and `rust_eh_personality` shim)
    for snake executables/cdylibs and as the host-compatible object (`host.rs`,
    without those two symbols) for Rust `std` hosts linking snake libraries
    (D022);
  - abort paths for overflow/division/bounds/contract failures with a
    source-location string (`snake_abort`);
  - process exit codes (0 success, nonzero failure).
- The runtime is linked by Clang as a static archive. Measured link command:
  `clang-19 -O0 -g <module.ll> <libsnake_runtime.a> -o <out>` (D003). The
  runtime archive is compiled from `crates/runtime/src/lib.rs` by
  `crates/compiler/build.rs` and embedded in the compiler binary; the driver
  materializes it to a temporary file for the link, and `SNAKE_RUNTIME`
  overrides the embedded archive. The full runtime defines a no-op
  `rust_eh_personality` shim so the toolchain's unwinding-built `core` objects
  link under `panic = "abort"`. The compiler also embeds
  `libsnake_runtime_host.a` (no panic handler/`rust_eh_personality`), written
  by `snake runtime --host -o <path>` for Rust `std` hosts (D022). The
  freestanding wasm runtime object (`crates/runtime/src/wasm.rs`, embedded as
  `snake_runtime_wasm.o`) is linked with Clang/wasm-ld for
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
      src/main.rs               # snake binary: check|build|run|trace|test|prove|emit|fmt|runtime
      src/manifest.rs           # dependency-free snake.toml parser (D033)
      tests/m0.rs               # file-based run/ui/IR harness + CLI checks
      tests/cache.rs            # warm executable cache hit/miss/env/bypass tests
      tests/modules.rs          # separate compilation module object cache tests (D110)
      tests/baseline.rs         # ignored timing harness (no assertions)
      tests/strip.rs            # --strip-checks IR/runtime/usage tests
      tests/manifest.rs         # snake.toml entry/default-output/error tests
      tests/fmt.rs              # formatter CLI + fixture token/idempotence sweep
      tests/oracle.rs           # interpreter vs native differential suite
      tests/trace.rs            # trace-mode golden tests
      tests/prove.rs            # proof-lite verdict golden tests
      tests/runner.rs           # deterministic `snake test` golden tests
      tests/interop.rs          # native snake -> Rust cdylib bridge/ABI tests
      tests/rust_to_snake.rs    # Rust std host + multi-library C-ABI tests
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
      src/runtime_core.rs       # shared snake_* C ABI implementation
      src/wasm.rs               # freestanding wasm32 runtime (zero imports)
  examples/hello.snake
  examples/fib.snake
  examples/rust_interop.snake   # snake -> Rust cdylib example
  examples/rust_bridge/         # standalone Cargo cdylib ABI shim
  examples/rust_library.snake   # Rust -> snake exported C-ABI library example
  examples/rust_host.rs         # standalone Rust std host example
  examples/rust_native_library.snake  # export "Rust" native crate example
  examples/rust_native_host/    # Cargo host consuming generated native crate
  examples/rust_native_bridge/  # cdylib with #[no_mangle] Rust ABI functions
  examples/rust_native_interop.snake  # extern "Rust" example
  examples/wasm_library.snake   # freestanding wasm32 export example
  examples/wasm_host.mjs        # Node host for the wasm example
  tests/
    run/<name>/                 # input.snake, expected.stdout/exit[/stderr]
    ui/<name>/                  # input.snake, expected.stderr or expected.ll
    oracle/<name>/              # input.snake, expected.stdout/stderr/exit
    trace/<name>/               # input.snake, expected.stdout/stderr/exit
    interop/                    # linked Rust-bridge native golden
    rust_to_snake/              # Rust host fixtures + library IR snapshot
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
- Async, traits/macros, rich stdlib, package registry, formatter reflow/config
  polish, general C FFI beyond the narrow Rust/C-ABI and pinned native Rust ABI bridge
  in §3.5; pure compile-time constants are implemented in D113, while
  higher language-level meta-programming (macros, `comptime` beyond pure
  constants, reflection, derives, syntax extensions) is a gated future
  direction with no syntax/evaluator until a new decision (D107);
  user-defined generics are an unscheduled future goal (D106), closures, traits,
  overloadable built-in types, reverse in-place or reverse unary operator
  methods, field/list-element targets for overloaded compound operators,
  tuple/pattern destructuring, and custom indexing. Language-level floats,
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
  `Option[List[T]]`, scalar `Result[ok, err]` over `Int`/`Bool` payloads, and
  affine `Result[Str, Str]` from
  D036/D095/D097/D100/D101/D102/D103/D104, aggregates, nested options, or
  owned `Str` returns on the native Rust ABI) are deferred
  (D020, D024, D026–D028, D036, D095, D097, D100, D101, D102, D103, D104).

## 9. Open decisions

Resolved during M0 (rationale in `docs/decisions.md`):

- Language/repo name, `.snake` extension, and `snake` CLI name: kept
  provisionally (D001).
- `print` is a builtin intrinsic (D002).
- Diagnostic format and stable codes (D004).
- Golden-test conventions and exact IR snapshots (D005).
- Target triple, Clang link command, and runtime embedding (D003).

Resolved during M1 (rationale in `docs/decisions.md`):

- Scope, typing, `for i in start..end`, `Str` `+` concatenation, truncating
  `/`/`%`, non-chained comparisons, and return-analysis rules (D007).
- Interpreter and `snake trace` CLI/event format (D008).
- Runtime/LLVM value ABI, overflow/division traps, shared trap messages, and
  temporary M1 string allocation without freeing (D009).
- `E0005` control-flow code, oracle/trace test conventions, and exact IR
  snapshot contents (D010).

Resolved during M2 (rationale in `docs/decisions.md`):

- `struct`/`enum`/`match` syntax, prelude `Option`/`Result` rules, local
  annotations, list/clone/indexing rules, and match exhaustiveness (D011).
- Copy/affine rules, `ref`/`mut ref` parameter model and borrow checking,
  deterministic drops on all exits, `Str`/`List`/aggregate representation, and
  runtime allocation/leak ABI (D012).
- Structured ownership MIR consumed by LLVM and interpreter, IR helpers and
  wrappers, trace rendering, and M2 fixture/snapshot scope (D013).

Resolved during M3 (rationale in `docs/decisions.md`):

- Source-aware spans, contract/invariant/assert/test/import syntax, `result`
  visibility, embedded snake prelude, and synthetic test functions (D014);
  import loading was later made module-scoped with explicit `pub` visibility
  and stable symbol mangling (D109).
- Contract/invariant/assert lowering to MIR `Check` statements and failure
  messages, in-tree deterministic proof-lite fragment/solver/verdict rules,
  `snake prove`/`snake test` CLI, deferred CFG MIR, and M3 fixtures (D015).

Resolved during the post-M3 Rust interop slice (rationale in
`docs/decisions.md`):

- Stable C-ABI-only boundary, no unwinding, and snake->Rust direction (D016).
- `extern "C":` syntax, `E0009`, `Int`/`Bool`/`Str` ABI mapping, borrowed
  string parameters, `snake_alloc` owned string returns, and reserved extern
  names (D017).
- `--link` driver/CLI model, Rust `cdylib` + `--export-dynamic`/rpath recipe,
  staticlib limitation, and no automatic Cargo invocation (D018).
- Interpreter/proof/IR boundary and native-only interop tests (D019).
- Example Rust bridge workflow and deferred ecosystem features (D020).

Resolved during the reverse Rust->snake interop slice (rationale in
`docs/decisions.md`):

- `export "C" def ...` surface syntax, export ABI/ownership (borrowed `Str`
  parameters, uniformly caller-owned `Str` returns freed with `snake_free`),
  reserved names, and export-only synthetic main (D021).
- Symbol-clash avoidance: library-mode IR with `internal` snake symbols and
  no `@main`, snake-only static archives (deterministic member name), a
  host-compatible runtime archive without panic handler/`rust_eh_personality`
  linked once by the Rust host, and measured two-library verification (D022).
- `--library` on `build`/`emit`, `runtime --host -o`, default `lib<stem>.a`
  naming, and usage errors (D023).
- Reverse-interop fixtures/examples, parser/resolver/UI/IR coverage, and
  measured test counts (D024).
- snake->Rust executable dynamic export surface limited to the runtime C ABI
  via a version script, with multi-cdylib linking tests (D025).

Resolved during the native Rust ABI slice (rationale in `docs/decisions.md`):

- Native Rust ABI profile pinned to `rust-1.96.0-x86_64-unknown-linux-gnu`,
  supported types (`Int`/`Bool`/borrowed `Str` parameters, no owned `Str`
  returns), measured aggregate/`String` exclusions, and `export "Rust"` /
  `extern "Rust"` validation (D026).
- `snake build --rust-crate` generated crate layout/name/build script and
  usage errors (D027).
- Native ABI fixtures, Cargo host test, examples, and measured counts
  (D028).

Resolved during the freestanding WASM slice (rationale in
`docs/decisions.md`):

- `--target wasm32-unknown-unknown` library-only scope, zero-import module,
  `"wasm-export-name"` + `@llvm.used` exports, wasm32 CStr ABI, freestanding
  `no_std` runtime/allocator/traps, and explicit rejection of externs,
  `export "Rust"`, and export-free modules (D029).

Resolved during the M4.2 performance slice (rationale in `docs/decisions.md`):

- Warm native executable cache for `build`/`run` without `--link`, keyed by
  IR/Clang/runtime identity/flags, with `SNAKE_CACHE`/`SNAKE_CACHE_DIR`
  controls and atomic entries; linked/library/wasm builds bypass it (D030).
- Ignored timing baseline harness (`crates/cli/tests/baseline.rs`) and dated
  measured results in `docs/benchmarks.md`; no timing budgets (D030).

Resolved during the M4.3 test-ergonomics slice (rationale in
`docs/decisions.md`):

- `snake test <file> [-k <text>] [--list]`: case-sensitive substring filter
  applied to running and listing, names listed one per line in declaration
  order, no-match filter is exit 2 with an explicit error, summary covers only
  selected tests, usage errors exit 2, no parser/HIR/MIR change (D031).

Resolved during the M4.4 check-stripping slice (rationale in
`docs/decisions.md`):

- Explicit `--strip-checks <proved|all>` on `build`/`run`/`emit`: `proved`
  strips only proof-lite-proved `ensures` checks, `all` strips all
  contract/invariant/assert checks; requires/unknown/failed ensures, asserts
  (under `proved`), overflow/bounds/leak traps, and interpreter paths remain;
  a stderr note with the removed count is always printed; usage errors exit 2
  (D032).

Resolved during the M4.5 manifest slice (rationale in `docs/decisions.md`):

- Minimal `snake.toml` `[package] name`/`entry` manifest in the current
  directory; omitted `<file>` resolves through `entry`, explicit files ignore
  it; default outputs use `name`; strict dependency-free parser with
  line-located errors (D033). Module object caching was deferred at that
  point (D030 cached executables); it is now implemented for multi-module
  native executables in D110 while single-module programs remain one
  translation unit.

Resolved during the M4.6 formatter slice (rationale in `docs/decisions.md`):

- Line-oriented canonical formatter (`snake fmt [--check] [<file>]`):
  4-space lexer-depth indentation, canonical token spacing/string escapes,
  preserved comments and relative comment depth, collapsed blank lines,
  idempotent token-stream-preserving output; `--check` exit 1 without writing;
  manifest fallback; imports not traversed (D034).

Resolved during the M4.7 CI matrix slice (rationale in `docs/decisions.md`):

- Clang/LLVM matrix gate: `scripts/ci.sh` (fmt check + workspace tests per
  Clang via `SNAKE_CLANG`), `.github/workflows/ci.yml` (Ubuntu 24.04, Clang
  19/20/23, Rust 1.96.0 + wasm target, Node 22), all CLI test helpers honor
  `SNAKE_CLANG`, and measured green legs on Clang 19.1.7/20.1.8/23.1.9
  (`docs/ci-matrix.md`) (D035).

Resolved during the post-M4 C-ABI list slice (rationale in
`docs/decisions.md`):

- C ABI maps `List[Int]`/`List[Bool]` to `%T.CList {ptr, i64}` with ownership
  transfer in both directions (snake->Rust moves the local; Rust->snake
  wrapper takes ownership and snake drops/frees; returns are caller-owned and
  freed with `snake_free`); other list shapes and the native Rust ABI remain
  unmapped; same wrappers apply to wasm32 C exports (D036).
- C ABI also maps `List[Str]` to `%T.CList` with `%T.CStr {ptr, i64}` elements
  whose element array and every string buffer transfer ownership in both
  directions; non-owned snake elements are cloned with `snake_str_clone`,
  nested lists remain unmapped, and the same wrappers apply to wasm32 C
  exports (D095).
- C ABI also maps recursively nested `List[T]` over `Int`/`Bool`/`Str` to
  `%T.CList` with `%T.CList` elements, converting and transferring ownership
  of every level's arrays and string buffers; other element types remain
  unmapped and the same wrappers apply to wasm32 C exports (D097).
- Scalar `Option[Int]`/`Option[Bool]` map to `%T.COption { i64, i64 }` (tag 0
  `Some`, tag 1 `None`, payload `i64` or normalized `Bool`) as copy values
  with the same wasm32 wrappers; non-scalar options, `Result` (until D103),
  aggregates, and list elements of option type remain unmapped (D100).
- Affine `Option[Str]` maps to `%T.COptionStr { i64, %T.CStr }` with string
  ownership transfer in both directions, cloned non-owned strings, `None`
  normalization, native SysV `sret`/`byval` handling, and flattened wasm32
  parameters; other non-scalar options, `Result` (partly mapped later by
  D103/D104), aggregates, list elements of option type, and options on the
  native Rust ABI remain unmapped (D101).
- Affine `Option[List[T]]` maps to `%T.COptionList { i64, %T.CList }` over
  supported list element types with recursive list ownership transfer,
  `None` normalization, native SysV `sret`/`byval` handling with per-type
  call slots, and flattened wasm32 parameters; nested options, `Result`
  (partly mapped later by D103/D104), aggregates, list elements of option
  type, and options on the native Rust ABI remain unmapped (D102).
- Scalar `Result[ok, err]` over `Int`/`Bool` payloads maps to
  `%T.CResult { i64, i64 }` (tag 0 `Ok`, tag 1 `Err`, `i64`/normalized `Bool`
  payload) as a copy value with direct native lowering and flattened wasm32
  parameters; non-scalar payloads, list/option elements, aggregates, and
  native Rust ABI results remain unmapped (D103).
- Affine `Result[Str, Str]` maps to `%T.CResultStr { i64, %T.CStr }` with
  active-variant string ownership transfer, non-owned clones, inactive-payload
  normalization, native SysV `sret`/`byval` handling with shared call slots,
  and flattened wasm32 parameters; mixed scalar/string payloads, list/option
  elements, aggregates, and native Rust ABI results remain unmapped (D104).

Resolved during the post-M4 struct method slice (rationale in
`docs/decisions.md`):

- Struct methods are top-level `def Type.method(self: Type | ref Type |
  mut ref Type, ...):` declarations on user structs, called as
  `value.method(args)`, desugaring to ordinary function calls with the
  receiver first; receiver modes reuse value/ref/mut-ref borrowing rules;
  methods cannot be exported, `.clone()` is reserved, and static methods,
  closures, and traits remain deferred (D037).
- Enum methods extend the same declaration/call rules to user enums (D040);
  receiver modes reuse value/ref/mut-ref borrowing and existing match/move
  rules, with no codegen or interpreter changes.

Resolved during the post-M4 place-assignment slice (rationale in
`docs/decisions.md`):

- Field and list-element place chains rooted in a local or reference parameter
  are assignable (`p.x = v`, `xs[i] = v`, `b.inner.v = v`, `self.x = v`);
  RHS is evaluated before target index expressions, old affine values drop
  before store, affine RHS moves, and immutable-ref/borrowed/moved roots are
  rejected. Lowering emits one MIR `Stmt::AssignPlace`; LLVM uses place
  pointers (`GEP` + bounds check) and the interpreter mutates shared slots;
  proof-lite marks it out of fragment (D038).

Resolved during the post-M4 compound-assignment slice (rationale in
`docs/decisions.md`):

- `+=`, `-=`, `*=`, `/=`, and `%=` apply to locals and D038 place chains with
  `Int` and (for `+=`) `Str`; RHS-before-index, single index evaluation,
  non-moving RHS operands, old-affine drop before store, and the same
  immutable-ref/borrowed/moved-root rejections as D038. Lowering emits one MIR
  `Stmt::CompoundAssign`; LLVM reuses the binary operation path; the
  interpreter logs local/place assignment events; proof-lite marks
  field/list-element targets out of fragment, while whole-local built-in
  targets are modeled later in D048 (D039).

Resolved during the post-M4 associated-functions slice (rationale in
`docs/decisions.md`):

- Dotted declarations without a leading `self` are associated functions on
  structs or enums, called as `Type.name(args)`, sharing the `(Type, name)`
  namespace with methods and enum variants; calls desugar to ordinary
  functions with normal argument rules (D041).

Resolved during the post-M4 swap slice (rationale in `docs/decisions.md`):

- Swap statements accept only the reversed-place form `a, b = b, a` for
  locals and place chains with equal types; places are evaluated once each,
  values exchange without drops or move-state changes, and lowering emits one
  MIR `Stmt::Swap` with LLVM/interpreter support; proof-lite reports `unknown`
  for place chains and models whole-local swaps in D048 (D042).

Resolved during the post-M4 parallel-assignment slice (rationale in
`docs/decisions.md`):

- Multi-target parallel assignment accepts `p1, p2, ... = e1, e2, ...` on
  existing locals/places; RHS expressions evaluate into hidden temporaries
  before target indices and left-to-right stores reuse ordinary
  `Assign`/`AssignPlace` drop/move semantics. The reversed two-place form
  stays D042 `Swap`; proof-lite reports `unknown` and havocs all target roots
  (D043).

Resolved during the post-M4 operator-overloading slice (rationale in
`docs/decisions.md`):

- User structs/enums overload `+ - * / % == != < <= > >=`, `and`/`or`, and
  unary `-`/`not` through `op_*` instance methods; dispatch applies only when
  the left/unary operand is a user type and resolves to an ordinary HIR
  function call with receiver-first arguments. Comparison and boolean
  (`op_and`/`op_or`) methods must return `Bool`, binary methods take self plus
  one operand, unary methods take self only, and built-in types are not
  overloadable (compound operator methods were added later in D046; boolean
  operators in D050 with reverse `op_rand`/`op_ror` added in D053, where
  forward overloaded calls do not short-circuit; reverse `op_rand`/`op_ror`
  with a `Bool` left parameter short-circuit since D084/D087).

Resolved during the post-M4 reverse-operator slice (rationale in
`docs/decisions.md`):

- Reverse `op_r*` methods on the right user struct/enum handle mixed
  operators after built-in and forward dispatch; the left operand still
  evaluates before the right receiver (HIR `ReverseCall`, MIR call with
  receiver first), and a missing `!=` falls back to `not (op_eq)` forward or
  reverse while explicit `op_ne`/`op_rne` wins (D045).

Resolved during the post-M4 compound-operator slice (rationale in
`docs/decisions.md`):

- User-type `target op= value` dispatches to in-place `op_iadd`/`op_isub`/
  `op_imul`/`op_idiv`/`op_imod` methods (`self: mut ref T`, 2 params,
  return `None`) as ordinary HIR calls; targets must be variables and
  built-in compound rules stay unchanged (D046).

Resolved during the post-M4 compound-fallback slice (rationale in
`docs/decisions.md`):

- Missing `op_i*` methods fall back to D044/D045 binary operator dispatch for
  `x op y`, desugaring to a local assignment when the result type matches the
  target; in-place methods still take precedence, mismatched result types are
  `E0004`, and user compound targets remain variable-only (D047).

Resolved during the post-M4 reverse-compound slice (rationale in
`docs/decisions.md`):

- Non-user local compound targets whose built-in compound rule does not apply
  fall back to reverse binary methods `op_radd`/`op_rsub`/`op_rmul`/`op_rdiv`/
  `op_rmod` on a user RHS type and desugar to `target = target op value` via
  HIR `ReverseCall` + local assignment when the method returns the target
  type; mismatched result types and field/list targets are `E0004`, and
  built-in/user-target precedence is unchanged (D079).

Resolved during the post-M4 proof-lite compound/swap slice (rationale in
`docs/decisions.md`):

- Proof-lite models built-in whole-local compound assignment (`+=`, `-=`,
  `*=` on modeled `Int` with constant multiplication) and whole-local swap
  (`Int`/`Bool` modeled symbols) by sharing `eval_binary` and exchanging
  environment symbols; field/list-element targets, `/=`/`%=`/`Str`, and
  parallel assignment remain `unknown` (D048; whole-local parallel assignment
  modeled in D049).

Resolved during the post-M4 proof-lite parallel-assignment slice (rationale in
`docs/decisions.md`):

- Proof-lite models whole-local parallel assignment by evaluating all RHS
  expressions against the pre-statement environment and storing modeled
  symbols left-to-right; field/list targets and out-of-fragment values remain
  `unknown` and havoc all target roots (D049).

Resolved during the post-M4 proof-lite range-`for` slice (rationale in
`docs/decisions.md`):

- Proof-lite analyzes range-`for` loops with explicit invariants, modeling
  once-evaluated bounds and a hidden iteration counter independent of body
  assignments to the loop variable; loops without invariants remain `unknown`
  (D051).

Resolved during the post-M4 proof-lite `for ... in list` slice (rationale in
`docs/decisions.md`):

- Proof-lite models list lengths (`len(list)`, pure list-literal lengths, and
  arbitrary parameter list lengths) and analyzes `for ... in list` loops with
  explicit invariants using an arbitrary fresh `Int`/`Bool` element each
  iteration; element values, indexing, and loops without invariants remain
  `unknown` (D052).

Resolved during the post-M4 proof-lite string-conflict slice (rationale in
`docs/decisions.md`):

- After origin-pair cancellation, string equality origins whose fixed leading
  or trailing literal characters disagree are modeled as `false`, making
  impossible concatenation equalities contradictory so the enclosing path is
  unsatisfiable; non-conflicting fixed boundaries and unknown-content
  boundaries keep the existing opaque-predicate behavior (D098).

Resolved during the post-M4 proof-lite boolean-search slice (rationale in
`docs/decisions.md`):

- Counterexample satisfiability falls back to bounded deterministic DPLL
  branching on the smallest Boolean variable when DNF expansion exceeds
  `CUBE_CAP`, returning `Sat`/`Unsat` only from fully explored assignments
  and `Unknown` at depth/node limits (D099).

Resolved during the post-M4 reverse-boolean slice (rationale in
`docs/decisions.md`):

- `Bool and value` / `Bool or value` dispatch to reverse `op_rand`/`op_ror`
  methods on a user right type after built-in and forward dispatch, using
  HIR `ReverseCall` (left operand evaluates first), `Bool` returns, and no
  short-circuiting for overloaded calls (D053). D084/D087 supersede the
  short-circuit rule for reverse Bool calls with a `Bool` left parameter
  (value, `ref`, or `mut ref`): HIR `ShortCircuitReverseCall` evaluates the
  left Bool once and skips the receiver/call when `False and value` or
  `True or value` already decides the result, passing the left operand as a
  value copy or a call-scoped reference according to its parameter mode;
  forward overloaded `and`/`or` and non-Bool left parameters remain eager.

Resolved as post-M4 direction (rationale in `docs/decisions.md`):

- The typed textual LLVM IR model/printer, centralized ABI classification,
  and Clang version/feature gate are implemented (D108) under the D107
  direction; named modules, explicit `pub` visibility, and stable symbol
  mangling are implemented in D109, separate compilation/module object
  caching for multi-module native executables is implemented in D110, and
  generic functions with resolver-time monomorphization are implemented in
  D111, generic instance methods/associated functions on concrete
  structs/enums in D122, and explicit call-site type arguments in D123
  (concrete HIR feeds borrowing, drops, MIR, interpreter, proof-lite, and LLVM
  unchanged; template contract spans/text are preserved).
- D112 records the staged acceleration direction and implements its first
  slice: central target/CPU/optimization profiles (`--opt`/`--cpu` on
  `build`/`run`, cache-isolated flags, unchanged default dev/wasm flags) and
  typed textual IR vector/lane primitives; D114 implements stage 2 with
  first-class fixed-width `Vector[Int|Bool, N]` values, lane operations,
  checked vector operators, interpreter/trace parity, proof-lite `unknown`
  behavior, and ABI rejection; D116 adds read-only `v[i]` lane indexing lowered
  to the existing `VectorLane` HIR/MIR path, D117 extends `v[i]` to
  assignment places, D118 adds vector length and min/max reductions, D119
  adds vector printing, and D120 adds lane-wise vector min/max and `reverse()`;
  D115 implements the first stage-3
  slice:
  structured `parallel_map(worker, count)` over top-level `(Int) -> Int`
  workers with no shared mutable state, native pthread workers, sequential
  deterministic interpreter/wasm execution, and synchronized runtime
  printing/allocation; D121 adds the optional immutable `Int` context form
  `parallel_map(worker, count, context)` over `(Int, Int) -> Int` workers;
  wider execution parallelism and GPU/Burn-style tracks remain gated by later
  decisions.
- D113 implements the first D107 meta level: pure top-level `const`
  declarations over scalar `Int`/`Bool`/`Str` values (resolver-time checked
  evaluation, direct-import `pub` visibility, literal inlining into HIR),
  moves the prelude to `crates/compiler/src/prelude.snake` via
  `include_str!`, and adds the repository-only `snake-dev outline <file>`
  helper. Reflection/derive, quote/splice, syntax blocks, and other meta
  features remain gated behind later decisions.
- Order module boundaries before user generics; track staged
  meta-programming as a gated future direction with typed/hygienic/budgeted
  evaluation and measurable token/task gates; reject LLVM C API bindings,
  JIT/second backend, textual macros, and unmeasured syntax compression or
  delta editing (D107).

Still open for later milestones:

- Closures.
- Per-module object caching/separation beyond native executables (libraries,
  wasm32, generated crates, `emit`), plus qualified module paths, re-exports,
  and field visibility.
- Generic structs/enums, generic operator methods, trait bounds, and generic
  exports/native ABI signatures (generic functions are implemented in D111,
  generic methods/associated functions in D122, and explicit call-site type
  arguments in D123; D106 guardrails still apply).
- Higher staged meta-programming levels (D107; level 1 pure compile-time
  constants is implemented in D113; reflection/derive, quote/splice, and
  syntax blocks need new decisions and measurement evidence).
- Remaining acceleration stages (D112/D114/D115/D116/D117/D118/D119/D120/D121): wider execution
  parallelism (shared-memory/atomics/synchronization surface, spawn/join or
  task handles, channels/cancellation, wasm threads), GPU/Burn-style
  acceleration, vector floats/tensors/ABI mappings, and any automatic
  vectorization work beyond the current opt-in `--opt`/`--cpu` profiles.
- Traits, dynamic dispatch, overloading built-in types, reverse in-place or
  reverse unary operator methods, field/list-element targets for overloaded
  compound operators, tuple/pattern destructuring, and custom indexing.
- Separate CFG MIR.
- M4 packaging/polish items are complete; see `docs/plan.md` §M4.
- WASI, standalone wasm executables, wasm host imports/JS glue, and wasm
  optimization work (deferred beyond D029).
