# Meta-programming design survey: ax

Source: `https://grok.com/bot/b2e4dd7c-3299-4ab6-b310-842cabb917ab`
Retrieved: 2026-12-26, via an isolated logged-in `site-login`/cloakbrowser profile.
Status: external survey input for later review; not a Snake decision. No code
or proposal here is adopted. Compare against D106 and [meta-survey-tern.md](meta-survey-tern.md)
before deciding anything.

## Captured proposal

The shared Grok Bot response proposes **ax**, described as a working name “short
to type, short to tokenize, one job: stage early, emit little.”

### Goals

- Minimize tokens agents and humans put in context, not just bytes on disk.
- One language for runtime and meta (Zig lesson); no second macro dialect
  (anti-Rust-proc / TH tax).
- Compress by specialization, derivation, canonical form, and named patterns —
  not only N:1 generics.
- LLVM for v0 codegen; bootstrap in Rust; self-host later.

### Non-goals (v0)

- Competing with Rust on unsafe niche control or Haskell on HKT purity day one.
- Stable ABI / huge std. Ship a kernel + reflection + LLVM emit.

### Core bet

Staging is the meta system. Everything else (generics, “macros,” derives,
conditional compilation, DSLs) is ordinary ax evaluated at stage 0 that builds
types, functions, and constants for stage 1+. Token win: agents read the
generator, never the expansion.

### Syntax shaped for BPE (stealing from Ahsare / toke / ll-lang)

- Tiny keyword set (~12–16): `fn`, `let`, `const`, `stage`, `type`, `trait`,
  `impl`, `if`, `else`, `match`, `ret`, `use`, `err`.
- No braces required for one-liners; significant indent or `:` blocks (one
  canonical pretty-printer — toke’s lesson).
- Prefer words that are single tokenizer tokens (`fn`, `impl`, `match`) over
  punctuation storms; forbid redundant `self.` / ceremony.
- One canonical form per construct (`ax fmt --canon`); agents never bikeshed
  style.
- Explicit stage marker at callsites when it helps agents: `map!(i32, …)` /
  `map @ i32`, so comptime args are visible (D’s clarity without D’s second list
  tax everywhere).

### Staging model (Zig × Terra × MetaML)

- Homogeneous: same AST, interpreter in the compiler (Rust sema first).
- Stages: 0 = compile/meta, 1 = runtime (open door to Terra-like runtime JIT
  later via LLVM ORC).
- Values of type `Type`, `Trait`, `Fn`, `Quote` exist only at stage 0.
- Partial evaluation: peel `@`/`!` args; leftover body is the specialized
  residual (classic MSP power example).
- Optional quote/splice as library sugar over typed AST nodes — Terra power
  without a second host language. Hygiene by default (TH lesson) via
  binder-aware splice.

### Types (Rust/Haskell × Zig)

- Parametric + traits/bounds (coherence like Rust: orphan rules) — agents get
  precise errors, not duck-template mush.
- Types-as-values like Zig: `fn Vec(T: Type) -> Type`.
- Associated types / simple GATs before full HKT; open a `Functor`-shaped trait
  later.
- Derives = stage-0 reflection: `derive(Ser, Debug, Eq)` is a function over
  `@typeInfo`, not a proc-macro crate graph.

### Compression catalog (first-class)

- **Specialize** — generics / stage peel (N bodies → 1 source).
- **Derive** — one line → impls.
- **Canon** — one surface syntax.
- **Pattern names** — strategy, newtype, typestate as std attributes that
  expand locally.
- **Token-sugar table** — reversible shorthands for hot idioms (Token Sugar
  paper), trained into docs/examples so models emit sugar.
- **Error codes** — `E014 StageUnknown` machine-readable (ll-lang); cheaper
  repair loops.
- **Interfaces as docs** — traits in context beat prose.

### Pipeline

```text
ax source → parse → stage-0 eval (Rust interpreter) → residual MIR
  → LLVM IR → object
```

Bootstrap: Rust compiler `axc0`; then `axc1` in ax. Build with `-fllvm` only
at first.

### Agent contract (in-box)

Ship `AGENTS.md` defaults: edit generators not expansions; `ax check --json`;
never dump LLVM IR unless asked; prefer `derive`/`@` over copy-paste.

Closing summary from the response:

> That’s the plate: Zig’s one-language staging + Rust’s trait coherence +
> Terra’s generative power as libraries + token-native surface + LLM-readable
> diagnostics, on LLVM, born in Rust.

The response then asks what to flesh out next: minimal grammar + example
programs, stage-0 / quote-splice semantics, Rust bootstrap crate layout, or
token-budget evaluation plan.

### Follow-up exchange

The next message asked for the GitHub source code of GHC and Zig. The response
pointed to GHC’s canonical repository `gitlab.haskell.org/ghc/ghc` (GitHub
`github.com/ghc/ghc` as a read/browse mirror) and Zig’s canonical
`codeberg.org/ziglang/zig` (GitHub `github.com/ziglang/zig` read-only after
the Codeberg move). Cookie/premium UI text from the share page is omitted.
