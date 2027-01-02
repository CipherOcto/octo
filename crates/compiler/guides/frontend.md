# Compiler front end and language surface (worker guide)

> **Canonical docs:** [docs/design.md](../../../docs/design.md), [docs/decisions.md](../../../docs/decisions.md), [docs/plan.md](../../../docs/plan.md). Read this guide before changing that area; the
> canonical documents above own semantics and measurements, and this guide
> records working invariants and decision pointers that must stay consistent
> with them. See the root [AGENTS.md](../../AGENTS.md) for repository rules and
> the other worker guides.

- **Python-ish, not Python-compatible.** No `.py` execution mode, no dynamic
  typing, no `eval`, no dual semantics. Indentation-based blocks are fine;
  Python object semantics are not.
- **One canonical pipeline:**
  `tokens → AST → resolve/types → typed HIR → borrow → owner lowering →
  structured MIR (with contract Checks) → LLVM IR text → clang-19 → executable`.
- **Declaration/field/variant/method attributes (D458, D520):** `@name`
  and `@name(args)` lines before top-level declarations (`pub`/`export`/
  `def`/`struct`/`enum`/`trait`/`impl`/`const`/`test`), struct fields, enum
  variants, trait method signatures, and impl methods; arguments are
  restricted to identifier, integer, string, or `Bool` tokens canonicalized
  as text, trailing commas are rejected, and attributes cannot attach to
  `module`/`import`/`extern` or other targets. The formatter and `octo-dev`
  outline/show render them and reflection includes trait/impl method
  attributes; the resolver rejects every attribute with `E0001` until C2
  expansion lands. Do not silently ignore attributes or attach them to
  unsupported targets.
- **Reflection schema (D459):** `meta.rs` owns the closed
  `octo-reflect-v1` schema (`DeclInfo`/`FieldInfo`/`VariantInfo`/`MethodInfo`/
  `AttrInfo`) encoded through `schema::CanonicalRecord` with fixed field order
  and source-span declaration ordering. Include declaration names, type
  spellings, visibility, spans, and declared attributes only; exclude
  function/test bodies, constant expressions, and contract clauses. Do not
  change field order or version without a decision and updated digest
  snapshots. `CanonicalRecord::decode`/`CanonicalValue::decode` (D472) strictly
  parse the same wire format and reject malformed/truncated/trailing input with
  `CanonicalDecodeError { offset, message }`; keep the encoder and decoder
  grammar in lockstep and cover both with round-trip and rejection tests.
- **Meta manifest cache semantics (D473):**
  `MetaExpansionManifest::decode_canonical` rejects malformed/non-canonical
  records and treats an empty module string as absent. Cache entries live at
  `<root>/meta-manifests/<manifest-digest>.octo-meta`, are validated against
  the schema before storing, and missing/corrupt/digest-mismatched/stale
  entries load as `None`; resolve roots through the shared cache helper rather
  than new environment variables.
- **Canonical meta values are tagged and versioned (D475):**
  `MetaValue::encode_canonical`/`decode_canonical` use `octo-meta-value-v1`
  records tagged `int`/`bool`/`str`/`list`/`tuple`/`record`/`syntax`, preserve
  record field order, and share syntax provenance/binder/span encodings with
  manifests; keep strict field validation and re-encode equality when adding
  value variants.
- **Canonical meta values cache by content digest (D477):**
  `MetaValue::digest_hex` keys `<root>/meta-values/<digest>.octo-value`
  entries; stores write canonical `octo-meta-value-v1` text, loads treat
  missing/corrupt/digest-mismatched files as `None`, malformed digest
  arguments error, and shared-root helpers use the driver cache root helper.
- **Canonical meta expressions are tagged and versioned (D479):**
  `MetaExpr::encode_canonical`/`decode_canonical` use `octo-meta-expr-v1`
  variant records with embedded D475 syntax values and decimal-text tuple
  indices; `digest_hex` keys cache material, and decoding validates field
  order, enum spellings, nested syntax kinds, and re-encode equality.
- **Meta evaluation cache keys include schema and limits (D480):**
  `evaluate_cached_meta`/`evaluate_cached_meta_with_context` use
  `<root>/meta-evals/<key>.octo-eval` records (`octo-meta-eval-v1`) keyed by
  expression digest, schema digest, `private_declarations`, and all limits;
  missing/corrupt/stale entries re-evaluate, failures are never cached, and
  disabled caching evaluates uncached.
- **Meta manifest build cache keys requests and limits (D481):**
  `build_cached_meta_expansion_manifest` uses
  `<root>/meta-manifest-builds/<key>.octo-build` records
  (`octo-meta-manifest-build-v1`) keyed by module, schema digest, ordered
  request position/expression digests, and limits; stores validate against
  the schema, loads re-validate decoded manifests, and misses re-build.
- **Canonical reflection schemas encode absent optionals as empty strings
  (D482):** `ReflectionSchema::encode_canonical`/`decode_canonical` use
  `octo-reflect-v1` records with fixed field order and empty-string absent
  optionals; decoding validates declaration kinds, bools, spans, and
  re-encode equality.
- **Reflection schema cache entries validate canonical round-trips (D483):**
  `store_reflection_schema_in` rejects non-round-tripping optional spellings
  and writes `<root>/reflection-schemas/<digest>.octo-reflect`;
  `load_reflection_schema_from` rejects malformed digests and treats
  missing/corrupt/digest-mismatched files as `None`.
- **Pure meta evaluator foundation (D460):** `meta.rs` owns
  `MetaExpr`/`MetaValue`/`MetaLimits`/`MetaError` and `evaluate_meta`.
  Evaluation is deterministic, uses checked 64-bit arithmetic and
  short-circuit booleans, and enforces `steps`, `memory_cells`, `output_nodes`,
  and `recursion_depth` budgets whose errors name the limit/cause and include
  the deterministic eval stack. Syntax values, declaration-metadata queries,
  quote/splice, and caches are separate C2.2 decisions; do not add source
  syntax or compiler pipeline hooks without one.
- **Meta metadata queries are capability-gated (D461):**
  `evaluate_meta_with_context` takes `MetaContext` with an optional
  `ReflectionSchema` and `MetaCapabilities { private_declarations }`;
  `MetaExpr::Decl` queries the closed `MetaDeclField` set with optional
  `DeclKind`, including ordered `attribute_names`/`field_names`/
  `variant_names`/`method_names`/`type_params`/`param_names`/`field_types`/
  `param_types` list queries, `attribute_args`/`variant_field_types`/
  `method_type_params`/`method_param_names`/`method_param_types`
  `List[List[Str]]` queries, `method_rets` `List[Str]` queries,
  `ret`/`ty`/`impl_trait`/`impl_target` (`Str`, empty when absent),
  `line`/`col`/`source` (`Int` source position, 0 when absent), and
  `field_attribute_names`/`field_attribute_args`/
  `variant_attribute_names`/`variant_attribute_args`/
  `method_attribute_names`/`method_attribute_args` per-member attribute
  queries (`List[List[Str]]`/`List[List[List[Str]]]`, D521), and
  `field_lines`/`field_cols`/`variant_lines`/`variant_cols`/`method_lines`/
  `method_cols` ordered per-member source-position `List[Int]` queries
  (D542). Hide
  private declarations unless the capability is
  enabled and return `MissingContext` when no schema is supplied.
- **Meta builtins are closed and arity-checked (D462):** `MetaExpr::Builtin`
  supports `len` (Str byte length; List/Tuple/Record count), `abs` (checked
  Int), `min`/`max` (two Ints, Bools false before true, or Strs in UTF-8 byte
  order), `to_str` (Int decimal, Bool `true`/`false`,
  Str pass-through), `contains` (two Str byte substring search), and
  `starts_with`/`ends_with` (two Str byte prefix/suffix matching),
  `index_of` (two Str first byte offset or `-1`; empty needle `0`), and
  `replace` (three Str non-overlapping replacement; empty pattern
  pass-through, or a List plus from/to values for structural element
  replacement after predicted memory-cell checking), `split` (two Str fields preserving empties; empty separator
  single element), `join` (List[Str] plus Str separator; empty list `""`),
  `trim`/`trim_start`/`trim_end` (Unicode whitespace trim variants),
  `to_lower`/`to_upper` (Unicode case
  mapping), `repeat` (Str or List plus Int count; zero/negative count yields
  `""`/`[]`; prechecks predicted memory cells and List size overflow),
  `is_empty` (Str/List/Tuple/
  Record emptiness), `chars` (Str to ordered single-character Str list), and
  `parse_int` (signed decimal Str to Int; malformed spellings are type errors,
  out-of-range values are `ArithmeticOverflow`), `range` (two Ints to an
  exclusive ordered Int list; non-positive span yields `[]`; prechecks
  predicted memory cells), `reverse` (Str scalar reversal or List element
  reversal), `slice` (List or Str plus two Int bounds to the `[start,
  end)` sublist/substring by element or character index; invalid bounds are
  `IndexOutOfBounds`), and `concat` (two Lists or two Str to their
  concatenation after predicted memory-cell checking); `contains` and
  `index_of` also accept a `List` plus any value using structural equality
  (`true`/`false`, first index or `-1`) while keeping the Str behavior,
  `starts_with`/`ends_with` also accept two `List` operands testing
  structural prefix/suffix matches, and
  `sort` (List of Int, Bool, or Str to a new ascending list: Int numeric,
  Bool false before true, Str UTF-8 byte order; empty list unchanged;
  prechecks predicted memory cells), `sum`/`product` (List of Int to checked
  Int addition/multiplication fold; empty list yields `0`/`1`), `dedup`
  (List preserving first occurrence of structurally equal elements),
  `keys`/`values` (Record to ordered field-name `List[Str]` or field-value
  `List`; non-record is a type error), `flatten` (List of List to one
  concatenated List; non-list elements are type errors; prechecks predicted
  memory cells), `zip` (two equal-length Lists to a List of two-element
  Tuples in order; unequal lengths are type errors; prechecks predicted
  memory cells), `clamp` (Int bounded to `[lo, hi]` with `lo <= hi`), and
  `sign` (-1/0/1 for negative/zero/positive Int), `first`/`last` (first
  or last List element or Str character; empty is `IndexOutOfBounds`), and
  `last_index_of` (two Str last byte offset or `-1` with empty needle byte
  length; List plus any value using structural equality, last index or
  `-1`), `count` (two Str non-overlapping substring count with empty
  needle `0`; List plus any value using structural equality), and
  `minimum`/`maximum` (homogeneous List of Int/Bool/Str extremes using sort
  ordering; empty is `IndexOutOfBounds`), `take`/`drop` (List or Str plus Int
  count selecting the first or remaining elements/characters clamped to
  length with predicted memory-cell checking), `has_key` (Record plus Str key
  presence), `get_or` (Record, Str key, and default value returning the
  field value or default), `minimum_index`/`maximum_index` (first index of
  the homogeneous List of Int/Bool/Str extreme using sort ordering; empty is
  `IndexOutOfBounds`), `split_whitespace` (Str to ordered non-empty words
  split on Unicode whitespace with predicted memory-cell checking), and
  `is_digit`/`is_alpha` (non-empty Str containing only ASCII digits or ASCII
  letters), `is_space`/`is_alnum` (non-empty Str containing only Unicode
  whitespace or ASCII alphanumeric characters), `chunks`/`windows` (List plus
  positive Int size producing ordered
  non-overlapping or overlapping chunk/window lists with predicted
  memory-cell checking), and `find_all` (two Str non-overlapping match byte
  offsets or List plus value structurally equal indices with predicted
  memory-cell checking), and `pad_start`/`pad_end` (Str, Int width, and Str
  fill producing left/right padded text with repeated fill and predicted
  memory-cell checking), `bytes` (Str to ordered UTF-8 byte-value Int list
  with predicted memory-cell checking), and `from_bytes` (Int byte list in
  0..=255 to validated UTF-8 Str with predicted memory-cell checking),
  `compare` (two same-kind Int/Bool/Str operands to -1/0/1 ordering), and
  `between` (value plus same-kind inclusive lower/upper bounds to Bool),
  `split_at` (Str or List plus Int index to left/right Tuple with
  out-of-range `IndexOutOfBounds` and predicted memory-cell checking), and
  `lines` (Str to ordered line list splitting on newline with trailing CR
  stripped and no final empty line after a trailing newline, with predicted
  memory-cell checking), and `sort_desc` (List of Int, Bool, or Str values to
  a new descending list with predicted memory-cell checking), `at` (List or
  Str plus Int index to element or one-char Str with out-of-range
  `IndexOutOfBounds`), and `remove_at` (List or Str plus Int index to value
  without that element/character with out-of-range `IndexOutOfBounds` and
  predicted memory-cell checking), `is_sorted` (homogeneous Int/Bool/Str list
  non-decreasing-order Bool), `is_sorted_desc` (non-increasing-order Bool),
  `rotate_left`/`rotate_right` (List plus Int count rotated left/right by the
  count modulo length with predicted memory-cell checking), and
  `strip_prefix`/`strip_suffix` (two Str operands removing a matching leading
  or trailing affix with predicted memory-cell checking), and `enumerate`
  (List to ordered index-element Tuple list with predicted memory-cell
  checking), and `transpose` (List of equal-length Lists to column Lists with
  predicted memory-cell checking), `intersperse` (List plus separator
  value inserted between adjacent elements with predicted memory-cell
  checking), `ord` (single-character Str to Unicode scalar Int), `chr`
  (valid Unicode scalar Int to one-character Str with predicted memory-cell
  checking), `parse_bool` (exact `true`/`false` Str to Bool), and
  `is_lower`/`is_upper` (non-empty Str whose characters are all Unicode
  lowercase or uppercase), `is_ascii` (non-empty Str whose characters are all
  ASCII), and `gcd`/`lcm` (non-negative Int greatest common divisor and least
  common multiple with overflow checks).
  Check
  arity before
  evaluating
  arguments; keep error variants/eval stacks deterministic and extend the
  builtin set only with a recorded C2.2 decision. Repository-only
  `octo-dev meta-eval <file> <expr> [--private]` evaluates a canonical
  `octo-meta-expr-v1` expression against the file's reflection schema with
  default limits and deterministic output (D500), and repository-only
  `octo-dev meta-manifest <file> <position:expr>...` builds and validates
  the canonical `octo-meta-manifest-v1` manifest from ordered splice
  requests against that schema (D517).
- **Meta syntax hygiene is deterministic (D463):** `MetaSyntax` carries
  `MetaSyntaxKind`, `MetaSyntaxProvenance` (`DefinitionSite`/`CallSite`/
  `Expansion(n)`), `MetaSyntaxBinder` origins, and spans; `MetaHygiene`
  provides monotonic counters and `__octo_<def|call>_<base>_<counter>` fresh
  names. Keep syntax cell/node accounting stable and do not add quote/splice
  or source syntax without a new C2.2 decision.
- **Meta splice positions are declaration-only (D465):**
  `MetaSplicePosition` covers `Decl`/`Field`/`Variant`/`Method`;
  `MetaExpr::Splice` requires a matching `MetaSyntaxKind` and returns
  `SpliceMismatch` with deterministic expected/actual kinds and eval stack.
  Expression positions and host expansion insertion require a new decision.
- **Meta syntax hygiene renaming is deterministic (D466):**
  `MetaExpr::Hygiene` requires a `Syntax` value, stamps provenance
  `Expansion(n)` from the evaluator's per-evaluation `MetaHygiene` counter,
  and renames each binder in order via `fresh_name` with its own origin while
  preserving kind and spans. Counters reset per top-level evaluation and
  separate expansions never share binder names; keep host expansion insertion
  behind a new C2.2 decision.
- **Meta expansion manifests are canonical (D467):**
  `MetaExpansionManifest` encodes module, schema digest, and ordered
  declaration-position expansions (`position`, `kind`, `provenance`,
  `expansion_id`, ordered `binders`, ordered `spans`) under
  `octo-meta-manifest-v1`; keep field order and provenance/binder/span
  encoding stable because content digests key future cache entries.
- **Meta manifest validation is deterministic (D469):**
  `MetaExpansionManifest::validate_against` checks the manifest schema digest
  first (`SchemaDigestMismatch { manifest, schema }`) and then each ordered
  expansion's position/kind pair (`PositionMismatch { index, position,
  expected, actual }`); keep diagnostic fields and rendering stable and do not
  wire manifest storage/cache without a new C2.2 decision.
- **Meta manifest construction shares one evaluator (D470):**
  `build_meta_expansion_manifest` evaluates ordered `MetaSpliceRequest`s with a
  schema-backed evaluator, threading monotonic hygiene counters and cumulative
  step/memory/recursion budgets across requests and enforcing a cumulative
  output-node budget reported with stack `["<manifest>"]`; keep request order
  and schema digest authoritative and do not add storage/cache wiring without
  a new C2.2 decision.
- **Struct/enum methods and associated functions (D037, D040, D041):**
  top-level `def Type.method(self: Type | ref Type | mut ref Type, ...):` on
  user structs or enums only; a leading `self` with the receiver struct/enum
  type makes an instance method, while no leading `self` makes an associated
  function called as `Type.name(args)` with no receiver. `self` in later
  parameter positions is rejected; members cannot be exported, `.clone()` is
  reserved, and associated names must not collide with instance methods
  (duplicate member) or enum variants (conflict while `Enum.Variant(args)`
  remains construction). Instances are called as `value.method(args)` and
  desugar to ordinary function calls with the receiver first (HIR
  `Type.method`, LLVM `@octo_fn_Type.method`); associated calls desugar to
  ordinary calls with no receiver. Value receivers copy/move, `ref`/`mut ref`
  receivers require a variable and reuse call-scoped borrowing, and a `mut
  ref` receiver may reassign `self`. Enum methods reuse existing match and
  move rules (matching a `ref` affine enum requires `.clone()` first).
  User structs/enums may overload `+ - * / % == != < <= > >=`, `and`/`or`,
  and unary `-`/`not` through ordinary instance methods named `op_add`,
  `op_sub`, `op_mul`, `op_div`, `op_mod`, `op_eq`, `op_ne`, `op_lt`, `op_le`,
  `op_gt`, `op_ge`, `op_and`, `op_or`, `op_neg`, and `op_not` (D044, D050).
  Dispatch applies only when the left/unary operand is a user struct/enum and
  the method exists; built-in Int/Bool/Str rules take precedence, binary
  methods take self plus one operand, unary methods take self only, and
  comparison and boolean (`and`/`or`) methods must return `Bool`. Overloaded
  `and`/`or` with a `Bool` right operand parameter in value, `ref`, or
  `mut ref` mode short-circuit forward (D138): the left receiver evaluates
  once first, then the right Bool operand once; decisive `left and False` /
  `left or True` skips the method and returns the deciding Bool, otherwise
  the method receives `[receiver, operand]` (value move/copy or call-scoped
  ref); non-`Bool` right operands stay eager ordinary calls (D050). Reverse
  `op_rand`/`op_ror` handle a user right operand with a `Bool` left operand
  (D053) and, when that operand parameter is `Bool` in value, `ref`, or
  `mut ref` mode, short-circuit the receiver/call for decisive
  `False and value` / `True or value` while reading the Bool left once
  (D084/D087). Reverse
  instance methods `op_radd`, `op_rsub`, `op_rmul`, `op_rdiv`, `op_rmod`,
  `op_req`, `op_rne`, `op_rlt`, `op_rle`, `op_rgt`, `op_rge`, `op_rand`, and
  `op_ror` dispatch on
  a user struct/enum right operand after built-in and forward dispatch
  (D045, D053); HIR `ReverseCall` evaluates the left operand before the right
  receiver while the lowered MIR call passes receiver first, and a missing
  `!=` automatically negates an existing `op_eq`/`op_req` call (explicit
  `op_ne`/`op_rne` wins; forward `op_eq` fallback precedes reverse dispatch).
  For a user struct/enum target, `+=`, `-=`, `*=`, `/=`, `%=` dispatch to
  in-place instance methods `op_iadd`, `op_isub`, `op_imul`, `op_idiv`, and
  `op_imod` (D046) with exactly 2 params (`self: mut ref T` plus one
  operand) and return `None`; local targets desugar to an ordinary HIR call
  with args `[target, operand]`, while field/list-element place targets use
  HIR `OperatorCompoundPlace` with a call-scoped `mut ref` place (D137) and
  evaluate the RHS before target indices. When `op_i*` is missing, fall back
  to D044/D045 binary operator dispatch for `target op value` (D047) and
  desugar to local/place assignment when the binary method returns the target
  type (result mismatch is `E0004`; missing methods report `E0004` with
  `T.op_iadd`, `T.op_add`, and `x = x + value` hints). Reverse in-place
  methods `op_iradd`, `op_irsub`, `op_irmul`, `op_irdiv`, and `op_irmod` on a
  user RHS type (D136) take exactly 2 params (`self` in value/`ref`/`mut ref`
  receiver mode plus `target: mut ref L`), return `None`, and dispatch on
  local and field/list-element place targets after target-owned in-place/
  binary methods and before reverse binary fallback; local targets use an
  ordinary HIR call `[receiver, target]`, place targets use
  `OperatorCompoundPlace` reverse-in-place with one-time place computation
  (D137). For non-user targets where the built-in compound rule does not
  apply, reverse in-place methods take precedence over reverse binary methods
  `op_radd`/`op_rsub`/`op_rmul`/`op_rdiv`/`op_rmod` on a user RHS type, which
  desugar to `target = target op value` when they return the target type
  (D079); local and field/list-element place targets are accepted for both
  reverse forms (D137). Vector-lane overloaded compound targets are rejected
  (`E0004`) while built-in lane compound assignment is unchanged; affine
  by-value target parameters on places are `E0006` move-outs. Generic
  operator methods follow the same template validation and monomorphization,
  with `OperatorCompoundPlace` rewriting type args and method argument order.
  Operators desugar to ordinary HIR calls on locals with receiver first;
  place targets add HIR `OperatorCompoundPlace` and MIR `CallArg::PlaceRef`
  reusing LLVM place pointers and interpreter writeback (no new codegen path).
  Forward boolean short-circuit HIR `ShortCircuitForwardCall` reuses MIR
  `If`/call lowering, evaluates receiver then operand once, keeps borrow/move
  checking conservative as if the call runs, and reports `unknown` in
  proof-lite. Proof-lite models place-target operator compound calls through
  the operator-method summaries for all four forward/reverse in-place/binary
  shapes with one-time place writeback, and routes literal-backed symbolic
  place reads through exact conditional literal selection (D250). Missing
  methods are `E0004` with a `def Type.op_name(...)` hint.
  D391 adds nominal traits (`trait Name:` bodyless method signatures with
  `Self`/`ref Self`/`mut ref Self` receivers), `impl Trait for Type:` blocks
  for user structs/enums in the trait's or type's module (exact signature
  match, no extra methods), static type-parameter bounds `[T: TraitA + TraitB]`
  on functions/methods/structs/enums, and static bound-driven method
  resolution via HIR `Callee::TraitMethod` that monomorphization checks against
  bounds and lowers to concrete impl methods. D392 adds optional generic trait
  method signatures (`def method[U: Trait](...)`), trait-qualified calls
  `Trait.method(receiver, ...)`/`Trait.method[T](...)`, generic impl targets
  `impl[T: Trait] Trait for Type[T]:` (one impl per trait/base type; impl
  methods list header params first and inherit header bounds; monomorphization
  checks bounds recursively through generic impl targets and combines receiver
  type args with method type args), and interface v6
  (`octo-module-interface-v6`/`octo-iface-v6:`) rendering public traits/trait
  method generic params, public-trait impl membership with generic target
  params, and bounds. Do not add dynamic dispatch/trait objects/dictionaries,
  blanket/overlapping specialized impls, trait generics/associated types,
  primitive/operator impls, qualified impl headers, or generic ABI forms
  without a new recorded decision and tests. Do not add closures, dynamic
  dispatch, vector-lane overloaded compound targets, affine by-value place
  target moves, reverse unary operators, eager lowering of short-circuiting
  Bool operands, or built-in operator overloading without a new recorded
  decision and tests.
- **Custom indexing (D128):** for user struct/enum values with no built-in
  List/Vector rule, resolver desugars `value[index]` to an ordinary instance
  method call `value.op_index_get(index)` (2 parameters, non-`None` return,
  receiver mode as declared) and `value[index] = new` for a variable receiver
  to `value.op_index_set(index, new)` (3 parameters, `self: mut ref Owner`,
  `None` return), evaluating receiver then index then value. Generic methods/
  owners infer and monomorphize like other calls; key/value types are the
  method parameter types. Built-in list/vector indexing keeps precedence;
  reads require a place base, protocol arity/receiver/return templates are
  checked at use sites, and custom index results are values, not places:
  projections (`v[i].field`, `v[i][j]`, `.clone()`), compound assignment
  targets, and swap/parallel targets are rejected. Keep protocol diagnostics
  and tests in sync; do not add custom-index place chains or value-returning
  setters without a new recorded decision and tests.
- **Octo branding (D205):** the language, CLI binary (`octo`), manifest
  (`octo.toml`), source extension (`.octo`), crate packages (`octo-*`),
  runtime/IR symbol prefix (`octo_*`), environment variables (`OCTO_*`),
  fixture paths, and docs use Octo with mascot 🐙; keep new user-facing naming
  on that prefix and do not add legacy `snake` aliases.
- **Structural tuples (D204):** parenthesized structural tuple types
  `(T1, T2, ...)` and tuple literals `(e1, e2, ...)` require at least two
  elements with non-`None` value types and preserve left-to-right element
  order; a tuple is `Copy` iff every element is `Copy`, and moves, clones,
  and deterministic drops process elements left-to-right. Numeric field
  access `value.0` requires a place base and participates in D038/D039/D042/
  D043 place targets; numeric fields are not callable, non-numeric or
  out-of-range fields are `E0003`, and single-expression parentheses remain
  grouping. Tuples lower to structural MIR `RValue::TupleLit`, interpreter
  `Value::Tuple`, and LLVM named aggregate `%T.T_<key>` types with
  element-order drop/clone helpers; proof-lite (D208) models tuple
  parameters, literals, numeric fields, nested tuple/struct/list shapes,
  destructuring bindings, tuple return summaries, D207 tuple match guards,
  and D211 tuple equality/inequality through the shared symbolic field/path
  machinery while out-of-fragment elements such as vectors stay `unknown`;
  partial destructuring binds modeled targets and leaves only unmodeled
  bindings out of the environment without poisoning unrelated facts (D249);
  ABI/const forms stay rejected. D211 adds structural `==`/`!=` only for
  tuples whose elements are recursively `Int`/`Bool`/`Str`/tuples, lowering to
  existing field reads and scalar comparisons after evaluating both tuple
  operands once; D212 adds lexicographic `<`/`<=`/`>`/`>=` only for tuples
  whose elements are recursively `Int`/tuples of `Int`.
  Parenthesized tuple destructuring statements `(p1, p2, ...) = expr` (D206)
  require at least two pattern entries (identifiers, `_`, or nested tuple
  patterns), evaluate the RHS once, declare fresh locals left-to-right (reject
  duplicate/already-declared names), consume whole affine RHS tuples (moving
  elements and dropping wildcard affine leaves), and leave unparenthesized
  D042/D043 forms unchanged; partial place-chain moves stay rejected. D389
  adds explicit `let name [: Type] = expr` fresh-local bindings (inferred or
  exact annotated type, never assigning an existing visible name, rejecting
  `let _` and shadowing) and `let (p1, p2, ...) = expr` with D206 pattern/
  ownership rules, lowering both to existing HIR `Assign`/`Destructure`. Tuple
  `match` patterns (D207) accept tuple scrutinees with
  parenthesized patterns (at least two entries), `_` wildcards, identifier
  bindings, `Int`/`Bool`/`Str` literals, nested tuple patterns, and `|`
  or-patterns (D383, alternatives must bind the same names at the same tuple
  positions and coverage/witness diagnostics come from standalone
  `pattern.rs`); the
  scrutinee evaluates once into a hidden local, matrix-style reachability and
  exhaustiveness diagnostics (`E0007`) run before lowering, shape/literal
  type errors are `E0004`, and lowering reuses `Block`/`Assign`/`If`/
  `Destructure` with the final exhaustive arm as the unconditional `else`;
  D217 adds guarded tuple arms `case Pattern if expr:` whose guards may use
  pattern bindings, evaluate via a cloned scrutinee so failed guards fall
  through without consuming affine values, exclude guarded arms from arm
  reachability coverage/exhaustiveness, and reject non-Bool guards (`E0004`);
  D561 gates guarded tuple-arm binding extraction behind the pattern tests so
  failed variant tests never read or drop payload fields from another variant;
  D384 adds enum/Option/Result match guards through cloned field locals and
  scoped `If` chains, and regular-function tuple parameter patterns
  `(a, b): (T1, T2)` through hidden parameter locals plus body-prologue
  `Destructure` (rejected on exported/extern parameters and functions with
  clauses); D385 adds enum/Option/Result top-level `|` or-patterns expanded
  per variant with identical binding names/positions/types, explicitly rejects
  reference patterns, and keeps custom-index projections/compound/swap/parallel
  targets rejected; D390 adds enum/Option/Result variant patterns nested inside
  tuple match patterns (`None`, `Some(...)`, `Ok(...)`, `Err(...)` for
  builtins; `Enum.Variant(...)`/`Enum.Variant` for user enums with a qualify
  diagnostic for bare names), lowers tests through HIR/MIR `IsVariant`,
  extracts payloads via a synthesized per-slot variant `Match` with hidden
  field locals, renders variant names in `E0007` witnesses, and merges
  compatible or-pattern alternatives; enum/Option/Result matches stay
  variant-based outside tuple positions and reject wildcard/literal/tuple
  patterns as variant patterns. D213 allows
  irrefutable tuple patterns (nested tuples and `_`) in enum/Option/Result
  variant fields such as `case Pair.P((a, b)):`, lowering each tuple field to
  a hidden field local plus an arm-prefix `Destructure` with `E0004` shape/
  arity diagnostics and `E0003` duplicate names. Do not add tuple ordering for
  non-integer tuples, `print`/`len`, tuple `ref` elements, reference
  patterns, tuple/pattern destructuring with partial moves, or tuple
  const/ABI/extern/export forms without a new recorded decision and tests.
- **Modules, visibility, and symbols (D109, D110):** a file may start with
  `module <name>` (else file stem); module names are unique ASCII identifiers
  and `prelude` is reserved. `pub` before top-level `def`/`struct`/`enum`/
  `const` (including methods) exposes names to direct importers; imports are
  non-transitive, and private/import collisions are diagnosed (`E0003`/
  `E0008`). User type names remain program-global; methods live in their
  owner type's module; public declarations cannot expose private user types;
  `main`/tests are entry-module-only; `extern` declarations stay
  program-global and unique; `export` is independent from `pub` and export
  symbols are unique program-wide. Entry-module functions keep
  `octo_fn_<name>`; non-entry functions use stable
  `octo_fn_m<len>_<module>_<name>` symbols stored in HIR/MIR `Function`
  (`module`, `symbol`) and collision-checked program-wide. Native executable
  `build`/`run` for programs with more than one code-bearing module compiles
  one scoped IR/object per module (`emit_module`/`emit_modules`), caches
  module objects as `obj-<digest>`, and caches executables as `exe-<digest>`
  under the D030 cache controls; module object and executable cache keys
  include each module's semantic cache identity (own interface fingerprint
  plus direct-import fingerprints, D135); `--link` builds bypass both caches
  (D110). Single-module programs, `emit`, libraries, wasm32, and generated
  Rust crates keep the whole-program path and existing cache format; D134 adds
  content-addressed whole-artifact caching for native static-library archives
  (`lib-<digest>`), freestanding wasm library modules (`wasm-<digest>`), and
  generated `--rust-crate` archives (reusing the library cache).
  `import "path" as alias` / `import prelude as alias` binds a module
  qualifier in the importing module's top-level namespace while retaining the
  unqualified public-name import (D131): qualified access covers public
  top-level functions/constants, struct constructors, enum variants/unit
  variants, and associated functions (`alias.func(...)`, `alias.CONST`,
  `alias.Type(...)`, `alias.Type.assoc(...)`, `alias.Enum.Variant(...)`),
  desugars to ordinary HIR calls/literals, local variables shadow aliases,
  malformed aliases are `E0001`, alias/collision conflicts are `E0008`, and
  missing/private members or alias-as-value are `E0003`. Do not add
  separate compilation for those other targets, alias-only imports, qualified
  type annotations, qualified `parallel_map` workers, `module.name` syntax, or
  globs without a new recorded decision and tests.
  `pub import "path"` (optionally `as alias`, where the alias stays local)
  re-exports the target module's public names through the importing module
  (D132): closure follows only explicit `pub import` edges transitively,
  carries public types and their public members, excludes private/export-only
  items and externs, uses ordinary visibility/collision checks (`E0008`), and
  ordinary imports remain non-transitive; interfaces emit canonical
  `re_exports` records and v3 format/fingerprint prefixes.
  Struct fields are module-private unless marked `pub field: Type` (D133):
  cross-module field access and positional construction require public fields
  (`E0003`), same-module methods/construction keep access, re-exported and
  monomorphized types retain field visibility, public enum variants/fields stay
  public, and interfaces/outline carry the field visibility marker; do not add
  field-level construction/privacy rules beyond this without a new recorded
  decision and tests.
- **Module interfaces (D129):** resolution derives a canonical
  `ModuleInterface` per source module before monomorphization and stores them
  in `Program::interfaces`; `crates/compiler/src/interface.rs` owns canonical
  ordering, renders, and versioned 128-bit FNV-1a fingerprints. Interfaces
  contain public declarations, exported ABI functions even when octo-private,
  extern declarations, sorted direct imports, and public function/method/
  associated-function contract clause texts (`requires`/`ensures`, D215);
  the canonical format is `octo-module-interface-v6`/`octo-iface-v6:` since
  D215/D391/D392; they exclude private declarations, tests, and synthetic monomorphized
  items, and are independent of bodies/comments/source paths. HIR carries
  declaring module/visibility metadata for grouping; MIR carries the
  interfaces onward (D135). Native multi-module libraries and generated Rust
  crate archives use scoped `lobj-`/`iface-`/`lib-` caches, and multi-module
  freestanding wasm libraries use scoped `wobj-`/`iface-`/`wasm-` caches with
  cross-module called functions external and other user functions/helpers
  internal (D219/D220/D221).
  `interface::cache_identity` combines a module's own fingerprint with its
  sorted direct-import fingerprints and the ordered dependency-trace closure
  (D135, D395) and feeds separate-compilation module object/executable cache
  keys. `dependency_trace`/`module_query_key` give deterministic DFS
  post-order dependency traces (rejecting cycles and missing modules) for
  per-module query keys. Persisted `iface-<key>` module artifacts are
  canonical `octo-interface-artifact-v1` records wrapping the rendered
  interface plus ordered trace lines and a `schema::canonical_digest_128`
  digest (`InterfaceArtifact::parse`/`render` enforce digest, embedded
  interface, header, and exact canonical text; reuse requires an artifact
  matching the current interface and closure or only that module recompiles,
  D395). `ModuleInterface::parse` accepts only byte-canonical current-version
  rendered text (optional final newline), reconstructs/validates items, and
  rejects tampered, unsorted, or malformed text without changing
  persistence/link behavior (D216). Do not consume interfaces for linking or
  other separate-compilation behavior without a new recorded decision and
  tests.
- **Pure compile-time constants (D113):** top-level `const NAME: Type = expr`
  and `pub const ...` support scalar `Int`/`Bool`/`Str` annotations only.
  Expressions are pure and acyclic: literals, unary `-`/`not`, binary
  arithmetic/comparison/equality/boolean/string-concatenation with ordinary
  typing rules, parentheses, and references to visible constants
  (own-module plus direct `pub const` imports); `and`/`or` short-circuit.
  Evaluation happens in the resolver with checked 64-bit arithmetic and
  div/mod-by-zero checks, then references are replaced by literal HIR
  expressions at use sites (no runtime constant symbols, no new downstream
  path); valid constants also remain as `hir::ConstDef` metadata. Constant
  names share the per-module top-level namespace (`E0003` duplicates/
  reserved, `E0008` import collisions). `E0010` covers invalid constant
  annotation types, non-constant expressions, unknown/non-visible constant
  references, cycles, checked overflow, and division/modulo by zero; type
  mismatches remain `E0004`. Do not add const generics/type parameters,
  collection/user-type/float constants, calls/control flow in constant
  expressions, runtime constant globals/ABI mappings, `comptime`/macro/
  reflection/derive/quote/splice syntax, or hidden source rewriting without
  a new recorded decision and tests.
- **Generic functions, members, and data types (D111, D122, D123, D126, D127):**
  top-level `def f[T](...)`, method/associated-function type parameters, and
  user-declared `struct Name[T, ...]`/`enum Name[T, ...]` declarations are
  validated against duplicate/built-in/user type names and resolved with
  resolver-stage `Ty::Param`/`Ty::Generic` templates. User generic type
  annotations (`Box[Int]`, `Pair[Int, Bool]`) require the declared arity;
  constructor/variant type arguments may be explicit (`Box[Int](x)`,
  `Maybe.Some[Int](x)`, `Maybe.Empty[Int]()`), inferred from field/variant
  arguments, or inferred from an expected annotation/return/argument type.
  Generic methods and associated functions on generic owners unify the
  receiver pattern; `.clone()` and move/copy/drop rules apply after concrete
  substitution. Generic operator methods (`op_*`, `op_r*`, `op_i*`) use the
  same receiver/operand/expected-result inference, carry concrete type
  arguments on reverse-call HIR for monomorphization (operator expressions
  have no explicit `[...]` syntax), and validate template arity/return/receiver
  rules before substitution (comparison/boolean methods return `Bool`,
  in-place methods take `mut ref` and return `None`); without traits/bounds,
  built-in operators on a bare type parameter remain `E0004`. Resolver-time
  monomorphization (`crates/compiler/src/mono.rs`)
  emits concrete HIR with reusable `name[Type, ...]` functions,
  `<template_symbol>__<mangle>` symbols, and concrete synthetic nominal
  structs/enums (`Name$<mangles>`) using depth 16 and 256 combined
  function/type instances per program; downstream stages never see
  `Ty::Param` or `Ty::Generic`. Direct recursive generic value cycles are
  rejected (`List[...]` indirection remains allowed), and generic ABI/export/
  extern/`main` signatures stay rejected (`E0009`). Static trait bounds exist
  through D392 (`[T: TraitA + TraitB]`, generic trait methods, trait-qualified
  calls, and generic impl targets), checked against concrete user-type impls
  and generic impl parameter bounds during monomorphization; blanket/overlapping
  impls, trait generics/associated types, primitive/operator impls, generic
  tuple/pattern generics, const generics, and type-erased/universal
  representations remain rejected. Do not add those, generic ABI signatures,
  or leak template placeholders downstream without a new recorded decision and
  tests.
- **Generics, meta-programming, and acceleration status (D106, D107, D108,
  D109, D110, D111, D112, D113, D122, D123, D126, D127, D128, D129, D130,
  D131, D132, D133, D134, D135, D136, D137, D138, D139, D140, D141, D142, D143, D144, D145, D146, D147, D148, D149, D150, D151, D152, D153, D154, D155, D156, D157, D158, D159, D160, D161, D162, D163, D164, D165, D166, D167, D168, D169, D170, D171, D172, D173, D174, D175, D176, D177, D178, D179, D180, D181, D182, D183, D184, D185, D186, D187, D188, D189, D190, D191, D192, D193, D194, D195, D196, D197, D198, D199, D200, D201, D202, D203, D204, D205, D206, D207, D208, D209, D210, D211, D212, D213, D214, D215, D216, D217, D218, D219, D220, D221, D222, D223, D224, D225, D226, D227, D228, D229, D230, D231, D232, D233, D234, D235, D236, D237, D238, D239, D240, D241, D242, D243, D244, D245, D246, D247, D248, D249, D250, D251, D252, D253, D254, D255, D256, D257, D258):** built-in
  `List[T]`/`Option[T]`/`Result[T, E]` generics, top-level generic functions
  and methods with monomorphization (D111/D122), explicit call-site type
  arguments (D123), user-declared generic structs/enums with concrete
  monomorphization (D126), generic operator methods (D127), reverse
  in-place compound operator methods (D136), field/list-element overloaded
  compound operator targets (D137), forward short-circuit boolean
  operator calls (D138), proof-lite internal provenance with deterministic
  unknown/budget causes (D139), proof-lite divisor precision with
  constant path refinement (D140), proof-lite bounded symbolic list-index
  reads (D141), proof-lite exact symbolic list-element writes (D142),
  literal-backed scalar, structural, enum, string, and nested-list symbolic
  list reads (including ragged nested lists D242 and payload-free opaque
  enum variants D243) and direct/nested symbolic-index list writes
  (D226/D227/D228/D229/D230/D231/D232), branching pure return-expression case
  summaries (D233),
  branching `mut ref` effect case summaries (D234), branch-summary condition
  struct/literal path resolution (D235), enum discriminant condition mapping
  with exhaustive case disjunctions (D236), string-equality branch predicate
  instantiation (D237), struct-field/list-element string-condition predicate
  mapping (D238), direct enum-parameter payload template/condition mapping
  with unrefined summary guards (D239), nested enum payload mapping through
  mapped enum paths (D240), nested enum literal-list symbolic selection
  (D241), ragged nested literal-list symbolic selection (D242), payload-free
  opaque enum conditional discriminant relation (D243), and
  proof-lite proved value-call summaries (D143), immutable-ref/statement-
  call summaries (D144), repeated-match enum payload preservation (D145), and
  call-site precondition assumptions with requires-only summary coverage
  (D146), clause-free call summary coverage (D147), `mut ref` call
  summaries with scalar statement effects (D148), mutating expression-call
  writeback for direct assignment/return (D149), struct/enum aggregate
  `mut ref` effect transfer (D150), and static string/list literal templates
  inside aggregate effects (D151), mutable-environment evaluation for nested
  mutating calls (D152), parameter-backed list element-write effects (D153),
  single symbolic-index list element-write effects (D154), and
  parameter-backed string length/origin effects (D155), and parameter-backed
  string container values (D156), list value-replacement effects (D157), and
  nested element write effects (D158), nested string effects (D159), and
  struct-parameter field path symbols (D160), derived struct-field path
  substitution (D161), literal-backed caller path resolution (D162), and
  value-parameter struct field resolution (D163), and literal value-list
  argument resolution (D164), constant-instantiated symbolic-index write
  resolution (D165), enum parameter/field value transfer (D166), pure
  return-expression templates (D167), branching pure return cases (D233),
  branching `mut ref` effect cases (D234), branch-summary condition
  struct/literal paths (D235), enum discriminant condition mapping (D236),
  string-equality branch-condition predicates (D237), struct-field/
  list-element string-condition predicates (D238), enum payload
  template/condition mapping with unrefined summary guards (D239), nested
  enum payload mapping through mapped enum paths (D240), nested enum
  literal-list symbolic selection (D241), ragged nested literal-list symbolic
  selection (D242), payload-free opaque enum conditional discriminant relation
  across selection and summary case instantiation (D243),
  tainted-havoc fallback for unknown
  `mut ref` effects (D168), path-backed havoc lists with tainted element reads
  (D169), reverse operator call summaries (D170), short-circuit operator call
  summaries (D171), loop call-mutation havoc (D172), distinct
  constant-offset symbolic list write keys (D173), compound-assignment
  RHS-before-target evaluation order (D174), built-in boolean short-circuit
  side-effect gating (D175), deferred-operand local refresh (D176),
  failed-mutating-literal-field gating (D177), contract-clause mutation
  tracking (D178), list-literal item side-effect modeling (D179), and
  discarded expression-statement side effects (D180), and nested place-chain
  index-read side effects (D181), nested fresh-list constant-index writes
  (D182), deeper fresh-list constant-index writes (D183), multi-key
  symbolic-list summary transfer (D184), linear equality path refinement
  (D185), scaled-coefficient linear equality refinement (D186),
  deterministic fresh nested-list element reads (D187), and nested
  fresh-shape list-template materialization in `mut ref` symbolic summaries
  (D188), nested fresh-shape leaf-template materialization (D189), and shared
  synthetic template identity (D190), compatible aliasable symbolic writes
  (D191), nested summary sibling-fact preservation (D192), summary
  pairing-metadata propagation (D193), compatible constant/symbolic
  list-write composition (D194), path-disjoint list write keys (D195), and
  path-disjoint summary write transfer (D196), caller-context summary
  writes (D197), expression-call context propagation (D198),
  variable-divisor sign bounds (D199), nonlinear multiplication sign bounds
  (D200), canonical nonlinear monomial identities (D222), variable-divisor
  quotient/remainder relations (D223), unknown-dividend-sign variable-divisor
  relations (D224), conditional remainder bounds for unknown-sign dividends
  (D225), unknown-sign nonzero-divisor quotient magnitude bounds (D244), DNF cube normalization/subsumption for repeated nested symbolic writes (D245), unknown-sign nonzero-divisor shared identity and conditional remainder bounds (D246), deferred plain-local nested place-chain index-step refresh (D247), shape-changing nested literal-list symbolic writes (D248), partial tuple destructuring with unmodeled fields (D249), place-target operator compound summaries and literal symbolic place reads (D250), partial parallel assignment with unmodeled RHS targets (D251), vector length constants (D252), vector literals and constant lane reads (D253), literal vector operations (D254), lane-wise vector operators (D255), symbolic vector lane reads (D256), constant vector lane writes (D257), branching aggregate return summaries (D258), literal-backed symbolic list reads (D226), small-dividend
  division/remainder identities (D201), and
  nonzero-divisor remainder bounds (D202), zero-dividend division/remainder
  identities (D203), structural tuple types/literals with numeric field
  places (D204), parenthesized tuple destructuring statements (D206), tuple
  match patterns with pattern-matrix reachability/exhaustiveness (D207),
  proof-lite structural tuple modeling (D208), structural tuple equality and
  inequality (D211), lexicographic tuple ordering (D212), tuple patterns in
  enum variant fields (D213), guarded tuple match arms (D217), CFG
  predecessor/dominance/frontier/back-edge
  analyses (D209), CFG block liveness analysis (D210), and CFG move/drop-state
  analysis (D214) exist;
  traits/bounds and generic ABI/export signatures remain future work ordered
  after named
  modules/separate compilation (D107; named module/visibility/stable symbols
  are implemented in D109, and separate compilation/module object caching for
  multi-module native executables in D110, generic functions in D111), the
  acceleration substrate (target/CPU/opt profiles plus typed SIMD IR
  primitives) is implemented in D112 with language SIMD/parallelism/GPU tracks
  gated behind later decisions, pure compile-time constants (D107 Level 1) are
  implemented in D113, and higher language-level meta-programming (macros/
  `comptime` beyond pure constants/reflection/derives/syntax extensions) is a
  gated future direction with no syntax/evaluator until a new decision (D107:
  typed staged evaluator, hygiene/provenance, budgets/capabilities, inspectable
  expansions, caching, measurement gate). While doing current slices,
  centralize type/ABI classification and generic recursion helpers rather
  than scattering new `List`/`Option`/`Result` matches, keep parser/resolver/
  backend stage boundaries, and do not add ad-hoc macro-like source rewriting
  or codegen hooks. See D106/D107 and the plan's “Future goals” section.

- **Gate boundaries (D409):** glob import syntax (`import "path" as *`) is rejected by the parser with an explicit `E0001` diagnostic; import aliases still use `as <ident>`. User type names stay program-global/unqualified (no module-qualified type identity or glob expansion). Generic `export`/`main`/`extern`/ABI signatures stay `E0009` rejected until concrete-instance transport and general aggregate ABI decisions; keep the `generic_export`/`generic_adt_abi` UI fixtures green.
