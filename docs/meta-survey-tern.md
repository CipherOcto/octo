# Meta-programming design survey: Tern

Source: `https://claude.ai/artifact/AuyGFf5W4aFznZHchiu7a6#8afd12d5-4386`
Retrieved: 2026-12-26, via an isolated logged-in `site-login`/cloakbrowser profile.
Status: external survey input for later review; not a Snake decision. No code
or proposal here is adopted. Compare against D106 before deciding anything.

## Captured content

The document is a proposal for a language called Tern (working name). All
syntax in it is proposed and none is implemented.

### Thesis

Tern minimizes the total tokens needed to get a correct program, not the
characters in one file. That total covers what a model reads, what it writes
and what it spends fixing errors.

> The last part matters. A 2026 study of coding agents found OCaml cost about
> 1.28–1.69× Python’s output tokens at comparable success rates. Rust and Java
> ranged from no significant difference to about 1.57×. The authors point to
> compile failures and error recovery, among other causes. A terse language
> that models get wrong is an expensive language.

Design rules, in priority order:

1. **One meaning, one spelling.** A canonical formatter leaves nothing to
   choose.
2. **Infer locally, state at boundaries.** Exported signatures are explicit
   or compiler-written; bodies carry almost no types.
3. **Familiar tokens beat clever symbols.** `for`, `if` and `match` are cheap
   and well known to models. New glyphs are often several tokens and always
   unfamiliar.
4. **Say it once.** Any fact stated twice is a compiler feature waiting to
   exist.
5. **Never require reading an expansion.** Generated code is queryable by
   signature.
6. **Every feature must pay rent.** It ships only if it saves tokens on a
   real corpus without raising the error rate.

### Lessons from prior systems

The best base is Zig’s single language for compile time and run time, plus
typed quoting for the cases where plain evaluation cannot create names or
syntax.

| System | Keep | Avoid |
|---|---|---|
| C preprocessor | Cheap to invoke | Text substitution, no scope or types |
| Lisp, Racket | Code as data, hygiene, phase separation | Uniform parentheses as the only surface |
| Rust `macro_rules!` and proc macros | Hygiene intent, derive ergonomics | Two extra dialects, separate crates, token streams without types |
| Template Haskell | Typed quotes and splices, reification | Verbose AST constructors, staging restrictions |
| C++ templates and `constexpr` | Zero-cost specialization | Accidental language, long instantiation errors |
| D | Compile-time function execution, `static if`, introspection | String mixins as a routine tool |
| Zig `comptime` | Types as values, one language, lazy instantiation | Unconstrained generics that fail deep inside a body; no syntax generation |
| Terra | Explicit staging, code generation straight to LLVM | Two languages with two type disciplines |
| Nim | Typed and untyped macros, AST templates | Many overlapping metaprogramming tools |
| Julia | Specialization, quote and interpolate | Compile latency, world-age surprises |
| Jai, Mojo | Compile-time execution close to ordinary code | Unrestricted build-time effects (Jai) |
| APL, K | Whole-collection operators | Rare glyphs, dense lines that are hard to repair |

### Core language

Tern is a statically typed, expression-oriented systems language with value
semantics and indentation blocks. Proposed syntax sample:

```tern
auto
use std.{io, json}

rec User(id:u64, name:str, email:str, age:u8=0)  +json +eq +ord

sum Shape
  Circle(r:f64)
  Rect(w, h:f64)

fn area(s:Shape) = match s
  Circle(r)  -> PI*r*r
  Rect(w,h)  -> w*h

fn load(path) -> [User]! =
  io.read(path)? |> json.parse?

fn main! =
  load("u.json")?
  |> filter(.age >= 18)
  |> sort_by(.name)
  |> each(print("{.name} <{.email}>"))
```

Token-saving choices named in the proposal:

- `rec` and `sum` declare data in one line per shape; `+json` derives code
  from the type.
- `.age` is a lambda over the implicit argument, so no name is invented.
- `|>` avoids temporaries that get named once and read once.
- `T!` means “T or error” and `?` propagates it; error sets are inferred inside
  a module, as are effects such as I/O and allocation.
- Memory is owned values with inferred borrows, plus an opt-in arena block.
  Lifetimes are never written; code the compiler cannot prove safe takes a
  copy or a handle and gets a diagnostic. The document calls this the riskiest
  choice.

### Metaprogramming model

One language at every stage, with four levels of power; programmers use the
weakest one that does the job.

| Level | Construct | Can do | Typical use |
|---|---|---|---|
| 1 | `$ value` or block | Evaluate at compile time | Tables, constants, static checks |
| 2 | `$for`, `$if`, types as values | Specialize and unroll over types and fields | Generics, serializers |
| 3 | `gen` with quote `` `…` `` and splice `~x` | Create declarations and names | Derives, state machines, bindings |
| 4 | `syntax` | Parse a delimited block at compile time | SQL, regex, shader, grammar DSLs |

A derive is an ordinary function from a type to declarations:

```tern
gen eq(T:Type) = `
  impl Eq for ~T
    fn ==(a, b) = ~(T.fields.map(f => `a.~f == b.~f`).fold(`and`, `true`))
`
```

Rules to keep it predictable:

- Quotes are typed (`Expr[T]`, `Decl`, `Pat`) and checked where written, not
  only where expanded.
- Names are hygienic by default; deliberate capture is spelled `~!name`.
- Generics take optional bounds, `fn max[T:Ord]`; exported generics require
  them, so errors land at the call site.
- Compile-time code is pure and deterministic. File or network access needs
  a declared build capability, and results are cached by content hash.
- Evaluation has a step budget that a module can raise explicitly.
- `syntax` blocks must be delimited and cannot change how the rest of a file
  parses.

### Compression mechanisms

N:1 generation is one of several axes; the larger savings are likely in what
an agent no longer has to read or repair. The document labels that ranking a
hypothesis to measure.

| Axis | Mechanism | What disappears |
|---|---|---|
| Repetition (N:1) | Families and tables | Near-identical declarations |
| Derivation | `+trait` on a type | Serializers, equality, CLI parsers, builders |
| Inference | Local types, effects, error sets | Annotations |
| Elision | Implicit argument, field punning, default args | Names and plumbing |
| Context | `with` blocks | Parameters repeated through call chains |
| Collections | Broadcast, pipelines | Loops and accumulators |
| Relations | Lenses and update syntax | Copy-and-modify code |
| Domain | `syntax` blocks | Builder chains and escaping |
| Specification | `check` and `ex` lines | Test scaffolding |
| Reading | `tern outline` | Loading whole files into context |
| Editing | Named-node patches | Rewriting unchanged code |

Families stamp declarations over a list or product:

```tern
auto
for (T, n) in [(i32,"i32"), (i64,"i64"), (f64,"f64")], op in [+, -, *]
  export fn vec_~(op.name)_~n(a, b:[T]) = a .~op b
```

This is shorthand for a level 3 generator and defines 9 functions. `.+` is
broadcast.

Tables hold data-shaped logic, checked for gaps and overlaps:

```tern
auto
table http_status(code:u16, text:str, retry:bool)
  200 "OK"           no
  429 "Too Many"     yes
  503 "Unavailable"  yes
```

Context passes a capability once:

```tern
auto
fn handle(req) using db:Db, log:Log = ...

with db=connect(url), log=stderr
  serve(8080, handle)
```

Update and specification stay next to the code:

```tern
auto
let u2 = u{age += 1, addr.city = "Recife"}

fn slug(s:str) = s.lower.split_ws.join("-")
  ex slug("Hello World") == "hello-world"
  check s => slug(slug(s)) == slug(s)
```

Deliberately left out: user-defined operators, implicit conversions,
whole-program type inference, and compressed one-letter keywords. Each saves
a little writing and costs more in reading or repair.

### Errors and tooling

Compiler output is part of the token budget; diagnostics are short,
structured, and point at source a person wrote.

```tern
E0412 users.tn:3 User +json: field token:Secret has no JSON codec
  via derive json(User)
  fix: add +json to Secret
```

- One root cause per report; follow-on errors are suppressed.
- Errors inside generated code show the generator call and the input that
  triggered it.
- A `fix:` line appears only when applying it type-checks.
- `tern outline mod` prints signatures, effects, and one-line docs, including
  generated items.
- `tern expand name` shows one expansion on demand.
- `tern patch fn:load` replaces a named node, so an edit never resends the
  file.
- `tern fmt` is the only layout. `--explain` gives the long form of any
  diagnostic.

### Compiler architecture

Bootstrap compiler in Rust emitting LLVM IR; elaboration and compile-time
execution call each other.

Pipeline:

```text
Parser (lossless tree with named nodes)
  -> Name resolution (hygiene, imports, syntax blocks)
  -> Type elaborator (local inference, typed quotes)
  -> Compile-time interpreter (sandboxed, budgeted, cached)
       evaluate -> new code -> re-enter elaborator until no work remains
  -> Tern IR (ownership checks, specialization)
  -> LLVM IR (optimization and debug info)
  -> Native binary
```

- Frontend: hand-written recursive descent with error recovery, keeping a
  lossless tree for formatter and patches.
- Scheduling: demand-driven queries (for example with salsa), so declarations
  resolve in dependency order and cycles are reported. A generator that
  reflects on a module sees only its declared inputs.
- Interpreter first: a bytecode VM for compile-time code gives determinism,
  sandboxing and cross-compilation; a JIT can come later if profiles justify
  it.
- Tern IR: ownership analysis and specialization before LLVM; identical
  instantiations are merged to limit code bloat.
- Backend: inkwell over a pinned LLVM version, with C ABI interop from the
  start. MLIR is not needed for the first release.
- Self-hosting: deferred until the language stops changing; the Rust compiler
  stays the reference.

### Measurement, roadmap and risks

Build the measurement harness before the compiler, because every syntax
choice is still a guess. Character counts mislead; the document cites a
RosettaCode comparison where APL’s unusual glyphs tokenized poorly while the
ASCII array language J did very well.

Primary metric: total tokens per task that passes hidden tests, including
reads and retries. Run across several model families against Python, Rust,
and Zig, on new code, edits to an existing codebase, and debugging.

| Phase | Deliverable | Gate to continue |
|---|---|---|
| 0 | Task corpus, token harness, paper syntax | Syntax variants ranked on real tokenizers |
| 1 | Parser, formatter, types, LLVM backend | Core programs run; diagnostics stable |
| 2 | `$` evaluation, generics, derives | Beats Rust on total tokens at equal pass rate |
| 3 | `gen` quotes, outline, patch | Edit tasks cost less than in Python |
| 4 | `syntax` blocks, `table`, contracts | Each feature pays rent on the corpus |
| 5 | Self-hosting | Language stable across releases |

Open risks named:

- **No training data.** Models will write Tern worse than Python. Familiar
  syntax, a short language card in context, and compiler-guided repair reduce
  this; Phase 0 should measure the card’s cost.
- **Inferred ownership** may produce surprising copies or errors that are
  hard to explain. Prototype it early, with reference counting as fallback.
- **Too much inference** makes code cheap to write and expensive to review;
  outlines and explicit export signatures are the guard.
- **Macro growth** could recreate private dialects; levels 3 and 4 should be
  visible in the outline and counted by a linter.
- The name “Tern” has not been checked for conflicts.
