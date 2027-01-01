# Backends, ABI, runtime, and toolchain (worker guide)

> **Canonical docs:** [docs/design.md](../../../docs/design.md), [docs/decisions.md](../../../docs/decisions.md), [docs/ci-matrix.md](../../../docs/ci-matrix.md), [docs/benchmarks.md](../../../docs/benchmarks.md). Read this guide before changing that area; the
> canonical documents above own semantics and measurements, and this guide
> records working invariants and decision pointers that must stay consistent
> with them. See the root [AGENTS.md](../../AGENTS.md) for repository rules and
> the other worker guides.

- **One LLVM backend.** LLVM IR is emitted as text and compiled by
  `clang-19` (or `OCTO_CLANG`). Do not add inkwell/llvm-sys, Cranelift, a JIT,
  or a C99 backend. The freestanding wasm32 library target is part of the
  design as of D029 and uses the same textual IR and `clang-19`/`wasm-ld`
  (`--library --target wasm32-unknown-unknown`, zero imports); do not add
  WASI, standalone wasm executables/`@main`, host imports, or a second wasm
  backend without a new recorded decision. D107 direction: keep the textual
  path and external Clang, but introduce a typed textual LLVM IR model/
  builder, Clang/LLVM version/feature gate, and centralized type/ABI/naming
  path before modules/generics; do not add LLVM C API bindings.
- **Acceleration substrate (D112):** target/CPU/optimization selection lives
  in `crates/compiler/src/target.rs` (`TargetProfile`); defaults remain native
  `-O0 -g` and wasm `-O0` (+ `-nostdlib`), and opt-in `--opt
  <0|1|2|3|s|z>` / `--cpu <generic|native|x86-64-v2|v3|v4|wasm-simd128>` on
  `build`/`run` are validated per target and hashed into cache keys. The typed
  textual IR model includes vector types (`<N x T>`), extra binary ops, and
  lane extract/insert instructions as the SIMD foundation with no language
  surface yet. Do not add language-level SIMD/float/tensor types or intrinsics,
  threads/parallel runtime APIs, GPU/Burn integration, LTO/PGO, or
  profile-override environment variables without a new recorded decision and
  tests; keep the default dev profile fast and default IR snapshots unchanged.
- **No exceptions or unwinding.** Bugs, bounds failures, and failed contracts
  abort with a source-located message. No proof assistant, no dependent types,
  no verified backend, no self-hosting in the prototype.
- **Bootstrap:** Rust stable (1.96.0 on the current host), Cargo workspace,
  no Bazel. Runtime is a `#![no_std]` Rust staticlib with `panic = "abort"` and
  a C ABI (`extern "C"`), linked by Clang. Port the runtime to the new language
  only after the language stabilizes.
- **No `unsafe` in programs written in the new language.** General C FFI is
  out of scope; the narrow Rust interop bridge in both directions is the only
  exception, and it must stay explicit and auditable:
  - stable C ABI: `extern "C":` + `--link`, `export "C"` + `--library` +
    `runtime --host` (design §3.5, D016–D025);
  - C ABI lists (D036, D095, D097): `List[T]` over `Int`, `Bool`, `Str`, and
    recursively nested lists maps to `%T.CList { ptr, i64 }` with ownership
    transfer in both directions (octo->Rust moves the local; Rust->octo
    wrapper takes ownership and octo drops/frees; returns are caller-owned
    and freed with `octo_free`; `Int` elements are contiguous `i64`, `Bool`
    elements one byte `0`/`1`, `Str` elements are `%T.CStr { ptr, i64 }` whose
    string buffers also transfer ownership with non-owned octo elements
    cloned via `octo_str_clone`, and nested-list elements are `%T.CList`
    converted recursively with every level's array ownership transferring;
    `%T.CList` is emitted only when used). Scalar `Option[Int]`/`Option[Bool]`
    map to `%T.COption { i64, i64 }` (tag 0 `Some`, 1 `None`, `i64` payload;
    copy values, D100), and affine `Option[Str]` maps to
    `%T.COptionStr { i64, %T.CStr }` (tag 0 `Some`, 1 `None`; string ownership
    transfers in both directions and non-owned octo strings are cloned via
    `octo_str_clone`; native SysV uses `sret`/`byval` for the 24-byte
    aggregate, wasm32 keeps flattened `(tag, ptr, len)` params and 24-byte
    sret returns, D101), affine `Option[List[T]]` maps to
    `%T.COptionList { i64, %T.CList }` over supported list element types with
    recursive list ownership transfer and the same native/wasm lowering
    (D102), and scalar `Result[ok, err]` over `Int`/`Bool` payloads maps to
    `%T.CResult { i64, i64 }` (tag 0 `Ok`, tag 1 `Err`, `i64`/normalized
    `Bool` payload; copy value, direct native lowering, flattened wasm32
    params with 16-byte sret return, D103), and affine `Result[Str, Str]` maps
    to `%T.CResultStr { i64, %T.CStr }` (tag 0 `Ok`, tag 1 `Err`;
    active-variant string ownership transfer with non-owned clones and
    inactive-payload normalization; native SysV `sret`/`byval` for the
    24-byte aggregate, flattened wasm32 params with 24-byte sret return,
    D104); list elements never include options or results and
    `Option[Result[...]]` stays rejected. Other element types/aggregates,
    nested options, mixed/non-scalar `Result` payloads, references, and all
    lists/options/results on the native Rust ABI stay rejected (`E0009`). The
    same wrappers apply to freestanding wasm32 C exports.
  - D393 replaces the C export/extern six-GP-slot wrapper limit with a shared
    SysV x86-64 argument placement planner in `abi.rs`: scalar/`Str`/list/
    option/result/struct/enum/tuple arguments fill six GP slots (hidden
    `sret` reserves slot 0), two-slot aggregates spill whole to the stack
    (`byval` on LLVM, inline words on owned) instead of splitting, memory
    aggregates are always stack-placed and do not consume GP slots, outgoing
    stack areas are 16-byte aligned, and signatures fail only when stack bytes
    exceed signed 32-bit displacements. The pinned Rust ABI profile stays
    six-slot.
  - D415 adds fixed-width scalar vector C-ABI values and list elements for
    `Vector[Int|Bool, N]` with `N` in `1..=16`: named `%T.CVector_<N>`
    aggregates of `N` `i64` words emitted only when used, `Bool` lane
    normalization to `0`/`1` in both directions, shared `abi.rs` placement
    (one/two lanes in GP slots, three or more lanes memory-passed with
    `byval`/hidden `sret`), and recursive C-ABI list rows. Other element
    types, out-of-range lanes, `Option`/`Result` over vectors, and Rust-ABI
    vectors stay rejected (`E0009`).
  - D416 generalizes standalone and C-ABI list-element scalar user structs
    to any non-empty count of `Int`/`Bool` fields: named
    `%T.CStruct_<Name>` rows carry `max(2, field_count)` `i64` words (one
    field keeps the zero second word), `Bool` fields normalize to `0`/`1`
    both directions, and `abi.rs` owns SysV placement (one/two fields in GP
    slots, three or more memory-passed with `byval`/hidden `sret`). Internal
    owned struct returns stay register-based through three qwords and use
    internal `sret` above that. `Option`/`Result` payloads and their list
    rows remain limited to one- or two-field scalar structs; zero-field and
    non-`Int`/`Bool`-field structs stay rejected (`E0009`).
  - D417 generalizes standalone and C-ABI list-element scalar structural
    tuples to any arity of at least two `Int`/`Bool` elements: named
    `%T.CTuple<N>` rows carry one `i64` word per element, `Bool` elements
    normalize to `0`/`1` in both directions, and `abi.rs` owns SysV placement
    (two elements in two GP slots, three or more memory-passed with
    `byval`/hidden `sret`). D423 extends scalar structural tuples to nested
    scalar tuples (each level at least two `Int`/`Bool`/nested-tuple fields):
    widths are recursively flattened scalar-leaf counts, nested tuples are
    flattened depth-first to `%T.CTuple<N>` rows and rebuilt into internal
    LLVM structs, `c_abi_scalar_tuple_bool_leaves` (a test-only shape
    descriptor since D447) records the `Bool`-leaf pattern while backends
    normalize structurally through enum-aware scalar aggregate conversions,
    and
    `Option`/`Result` payload rows key widened `%T.COptionTuple_<leaves>`/
    `%T.CResultTuple_<OkLeaves>_<ErrLeaves>` rows by flattened leaf count
    while flat two-element payloads keep the legacy 24-byte rows. Non-scalar
    leaves, one-element nested tuples, and other tuple positions stay
    rejected (`E0009`).
  - D418 generalizes standalone and C-ABI list-element scalar-payload user
    enums to any number of `Int`/`Bool` fields per variant: zero-/one-field
    enums keep 16-byte `%T.CEnum` rows and two GP slots, multi-field enums use
    per-enum `%T.CEnum_<Name>` rows of `(1 + max_fields).max(2)` `i64` words
    with `Bool`/tag/inactive-word normalization, and `abi.rs` owns SysV
    placement (multi-field enums memory-passed with `byval`/hidden `sret`).
    `Option`/`Result` payloads and their list rows remained limited to zero-
    or one-field scalar enums through D418; non-`Int`/`Bool` or
    nested-payload enums stay rejected (`E0009`).
  - D419 extends C-ABI `Option`/`Result` payload values and list rows over
    scalar user enums to any number of `Int`/`Bool` fields per variant:
    zero-/one-field payloads keep the legacy 24-byte
    `%T.COptionEnum`/`%T.CResultEnum` rows, while wider payloads use
    `%T.COptionEnum_<Name>`/`%T.CResultEnum_<Ok>_<Err>` rows of
    `1 + max(payload C words)` `i64` words with normalized outer/inner tags,
    normalized `Bool` fields, and zeroed inactive/short-side words; `abi.rs`
    owns defs-aware row sizing and `byval`/hidden-`sret` memory placement,
    and LLVM/owned/wasm share matching list strides.
  - D420 extends C-ABI `Option`/`Result` payload values and list rows over
    scalar user structs and scalar structural tuples to any field/element
    count: one-/two-field struct and two-element tuple payloads keep the
    legacy 24-byte `%T.COptionStruct`/`%T.CResultStruct`/
    `%T.COptionTuple`/`%T.CResultTuple` rows, while wider payloads use
    `%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>` and flattened
    `%T.COptionTuple_<N>`/`%T.CResultTuple_<Ok>_<Err>` rows of
    `1 + max(payload C words)` `i64` words with normalized outer tags and
    payload `Bool` fields and zeroed inactive/short-side words; `abi.rs` owns
    widened row sizing and `byval`/hidden-`sret` memory placement, and
    LLVM/owned/wasm share matching list strides.
  - D421 extends C-ABI `Option`/`Result` payload values and list rows over
    fixed-width scalar vectors `Vector[Int|Bool, N]` (`1..=16`): payloads
    carry `lanes.max(2)` C words (one-lane padding zeroed), rows use
    `%T.COptionVector_<N>`/`%T.CResultVector_<OkN>_<ErrN>` of
    `1 + max(payload C words)` `i64` words with normalized outer tags,
    normalized `Bool` lanes, and zeroed padding/inactive/short-side words;
    `abi.rs` owns payload/row sizing and `byval`/hidden-`sret` memory
    placement, and LLVM/owned/wasm share matching C (`1 + max(2, N)`) and
    internal (`1 + N`) list strides.
  - D422 raises the shared direct nested scalar/affine-string `Option`
    C-ABI chain depth bound from 31 to 63 through
    `abi.rs::MAX_NESTED_OPTION_CHAIN_DEPTH` (consumed by `machine_ir.rs` and
    `llvm_ir.rs`); depth 64 and deeper stay rejected, layouts/normalization
    are unchanged, and owned scratch/staging stays dynamically sized (D379).
  - D423 admits recursively nested scalar structural tuples in every scalar
    tuple C-ABI position (standalone values, list elements, and `Option`/
    `Result` payloads and rows): each level has at least two
    `Int`/`Bool`/nested-tuple fields, C widths use flattened leaf counts,
    `Bool` leaves normalize at every depth, and nested tuples pass/return
    through `byval`/hidden `sret` (any nested tuple has at least three
    leaves). Wasm32 exports flatten standalone nested tuples to their leaf
    words.
  - D424 admits C-ABI `Result` values and `List[Result[...]]` rows mixing
    plain scalar `Int`/`Bool` sides with enum-shaped scalar sides (user enum,
    scalar `Option[Int|Bool]`, or scalar `Result[Int|Bool, Int|Bool]`):
    plain sides use conceptual two-word `{value, 0}` side rows with `Bool`
    non-zero-to-true normalization and zeroed padding, narrow
    both-enum-shaped pairs keep `%T.CResultEnum`, and widened pairs use
    `%T.CResultEnum_<OkTag>_<ErrTag>` rows of `1 + max(payload C words)`
    words with `Int`/`Bool`/enum-name/`Option`/`Result` tags; `abi.rs` owns
    classification/sizing/SysV placement, LLVM side conversion helpers feed
    the existing named-row conversion, owned `x86_64.rs` excludes
    `ScalarOption`/`ScalarResult` from enum-shaped classes and emits matching
    two-word side rows, and wasm32 uses the same widened out-buffer/list
    layout. Plain/plain `Result[Int|Bool, Int|Bool]` keeps `%T.CResult`,
    plain `Option[Int|Bool]` keeps `%T.COption`.
  - D425 admits recursively nested safe enum-shaped scalar `Option`/`Result`
    compositions over nested scalar option chains and plain scalars as `Result`
    sides, standalone values, and `List[...]` rows (for example
    `Result[Option[Option[Int]], Int]`,
    `Option[Result[Option[Int], Int]]`,
    `Option[Result[Option[Option[Int]], Int]]`, nested scalar `Result`
    sides, and `Option[Option[Result[Int, Bool]]]`). User enums stay excluded
    from nested composite sides; pure scalar option chains keep their
    `ScalarOption`/`NestedScalarOption` classification (depth 64+ rejected)
    through `is_c_abi_pure_scalar_option_chain`; row widths recurse as
    `1 + inner words`/`1 + max(ok, err)` and LLVM named-row tags as
    `Option_<inner>`/`Result_<ok>_<err>`. Nested scalar option C rows are
    nested `{ i64, %T.COption... }` structs, so enum side-word bridging uses
    `emit_cabi_nested_scalar_option_fields`/
    `emit_build_cabi_nested_scalar_option`; owned `emit_enum_payload_row_norm`
    recurses with row offsets and `emit_wide_scalar_user_enum_row_at` keeps
    base registers and `rax` intact.
  - D426 admits affine user structs with at least one field, every field
    `Int`/`Bool`/`Str`, and at least one `Str` field as standalone
    extern/export values and C-ABI list elements (including nested lists and
    `Option[List[...]]` compositions) while keeping `Option`/`Result` payloads
    over affine structs rejected. Shared `abi.rs` descriptors
    `is_c_abi_affine_struct_type`/`c_abi_affine_struct_c_words`/
    `c_abi_affine_struct_passing` size `%T.CStructAffine_<Name>` rows at
    `max(3, words)` qwords (`Int`/`Bool` one word, `Str` `{ptr, len}` two
    words) with always-memory SysV `byval`/hidden-`sret` placement; LLVM
    conversion helpers `emit_cabi_affine_struct_from_octo`/
    `emit_octo_affine_struct_from_cabi` transfer owned `Str` buffers, clone
    borrowed literals with `octo_str_clone`, and normalize `Bool` words, and
    owned `x86_64.rs` uses `emit_c_affine_struct_row`/
    `emit_internal_affine_struct_row` plus stride-aware list-row helpers
    (`24`-byte C rows vs `32`-byte internal rows for `Rec { id: Int; name:
    Str }`); wasm32 exposes the same rows through out buffers and flattened
    row words.
  - D427 admits `Option[S]`/`Result[S1, S2]` values and list rows over
    affine user structs (including mixed scalar/affine struct `Result` sides
    and nested list/`Option[List[...]]` compositions) with
    `%T.COptionStruct_<Name>`/`%T.CResultStruct_<Ok>_<Err>` rows of
    `1 + max(payload C words)` words. Machine-IR and owned code classify
    affine-payload struct options/results as non-Copy owned/caller-owned, so
    extern arguments lower as `CallArg::Owned(OwnedVal::Local)` and owned
    codegen clears the affine enum drop flag after conversion. Direction-aware
    helpers (`emit_struct_option_row_from_c`/`to_c`,
    `emit_struct_result_row_from_c`/`to_c`, `emit_struct_side_from_c`/`to_c`)
    convert only the active side, transfer/clone `Str` buffers through
    `octo_str_clone`, zero inactive and short-side words, and pad to the wider
    C side; extern returns stage C words into a separate block before
    expanding in place. Wasm32 uses 4+-word out buffers and matching C list
    strides.
  - D428 admits affine structural tuples (at least two elements, every leaf
    recursively `Int`/`Bool`/`Str`, at least one `Str` leaf) as standalone
    values, list elements, and `Option`/`Result` payload values and list rows.
    Shared `abi.rs` helpers `is_c_abi_tuple_shape`/`c_abi_tuple_has_str`/
    `is_c_abi_affine_tuple_type`/`c_abi_tuple_c_words`/
    `c_abi_affine_tuple_passing` size `%T.CTupleAffine<W>` at
    `Int/Bool leaves + 2 * Str leaves` qwords with always-memory SysV
    `byval`/hidden-`sret` placement; `Option`/`Result` rows use
    `%T.COptionTuple_A<W>`/`%T.CResultTuple_<OkTag>_<ErrTag>` of
    `1 + max(side C words)` words (affine tag `A<W>`, scalar tag arity, mixed
    sides allowed). LLVM conversion helpers transfer owned `Str` buffers,
    clone borrowed literals with `octo_str_clone`, and normalize `Bool`
    leaves; owned `x86_64.rs` uses offset-aware recursive
    `emit_c_affine_tuple_row_at`/`emit_internal_affine_tuple_row_padded_at`,
    `emit_tuple_side_from_c`/`to_c`, and tuple `Option`/`Result` row helpers
    that convert only the active side, preserve base registers across
    `octo_str_clone`, and zero inactive/short-side words. Machine-IR and
    owned code classify affine tuple payloads as non-Copy owned/caller-owned;
    extern arguments lower to `CallArg::Owned(OwnedVal::Local)` and owned
    codegen clears the enum/tuple drop flag after conversion. Wasm32 exposes
    affine tuple rows through out buffers plus flattened row-word arguments
    and matching C list strides.
  - D429 admits affine-payload user enums (D431 generalizes to zero or more
    `Int`/`Bool`/`Str` fields per variant, at least one `Str` field) as
    `Option`/`Result`
    payload values and `List[...]` rows, alongside mixed scalar/affine-enum
    `Result` sides and plain `Int`/`Bool` mixed `Result` sides. Shared
    `abi.rs` predicates `is_c_abi_user_enum_payload_type`/
    `is_c_abi_user_enum_list_payload_type` mirror scalar-enum-plus-affine-enum
    admission, and `c_abi_enum_payload_c_words` returns the affine enum's
    flattened C row width (`max(3, 1 + widest variant C payload words)`).
    `Option[E]`/`Result[E1, E2]` rows reuse `%T.COptionEnum_<Name>`/
    `%T.CResultEnum_<Ok>_<Err>` with the affine payload's full C row words; machine
    IR and owned code classify those values as non-Copy owned/caller-owned,
    so extern arguments lower to `CallArg::Owned(OwnedVal::Local)` and owned
    codegen clears the enum drop flag after conversion. LLVM forward
    conversions branch with `cond_br` so inactive affine payloads never
    clone/consume, while reverse conversions stay branchless because inactive
    payloads are not dropped. Owned helpers `emit_enum_side_from_c`/`to_c`,
    `emit_enum_option_row_from_c`/`to_c`, and
    `emit_enum_result_row_from_c`/`to_c` convert only the active side;
    `emit_c_affine_user_enum_dispatch` takes the C row base in `r8` and the
    internal row base in `rdx`, while
    `emit_affine_user_enum_internal_dispatch` takes the internal row base in
    `r8` and the C row base in `rdx` and saves both in scratch slots across
    `octo_str_clone`. Per-field case bodies walk flattened C words in order
    (`Int`/`Bool` one word, `Str` pointer+length) and internal field offsets
    from `layout.rs::enum_info_ty`, zeroing inactive/trailing words. Wasm32 exposes
    affine-enum `Option`/`Result` rows through 32-byte-or-wider out buffers
    plus flattened row-word `i64` arguments, with explicit `Str` params as
    borrowed CStr `(ptr i32, len i64)`.
  - D430 admits mixed plain `Int`/`Bool` and scalar or affine user-struct
    `Result` C-ABI sides as standalone values and list rows. Shared
    `abi.rs::is_c_abi_struct_result_shape` admits each side as plain
    `Int`/`Bool` (two `{value, 0}` C words with `Bool` normalization) or an
    eligible struct with at least one struct side (`machine_ir.rs` mirrors
    via `is_c_abi_struct_result_sides`); plain/plain stays `ScalarResult`.
    Narrow struct rows reuse `%T.CResultStruct`, wider rows use
    `%T.CResultStruct_<Ok>_<Err>` with plain-side tags `Int`/`Bool` and
    struct-side tags, active-side padding and inactive/short-side zeroing,
    and matching C/internal list strides. Any affine struct side classifies
    as non-Copy owned/caller-owned, lowers extern args to
    `CallArg::Owned(OwnedVal::Local)`, transfers/clones only the active `Str`
    side, and clears the enum drop flag after conversion. Owned wrappers and
    legacy extern/export/list-row sites share
    `c_abi_struct_result_side_ty`/`c_abi_struct_result_sides_ty` with
    structure-aware payload normalization (`emit_gp_agg_norm`/
    `emit_legacy_payload_norm_to`, D447; the former flat `Bool`-flag side
    helpers were deleted); wasm32 exposes rows through out buffers plus
    flattened row-word `i64` arguments while explicit `Str` params remain
    borrowed CStr `(ptr i32, len i64)`.
  - D431 generalizes affine-payload user enum variants beyond D346/D347's
    zero/one-field shape to any number of `Int`/`Bool`/`Str` fields per
    variant with at least one `Str` field somewhere. Shared
    `abi.rs::is_c_abi_affine_user_enum_type` and
    `machine_ir.rs::is_c_abi_affine_user_enum` accept that profile;
    `c_abi_affine_user_enum_c_words` computes `max(3, 1 + max flattened
    payload words)` (one word per `Int`/`Bool`, two per `Str`), and
    `c_abi_affine_user_enum_passing` places every row by memory. Rows that
    fit three words keep `%T.CEnumAffine`; wider rows use
    `%T.CEnumAffine_<Name>` collected by
    `llvm_ir.rs::collect_affine_user_enum_uses`, and
    `cabi_affine_user_enum_llvm` is the single-source type selector for
    conversion, extern/export, and list-row sites. Owned
    `x86_64.rs::c_abi_affine_user_enum_c_qwords` must match the shared ABI
    width; `type_scratch_qwords` reserves `c_words + 2` qwords per scratch
    block for dispatch save slots, `emit_c_affine_user_enum_list_row`/
    `emit_internal_affine_user_enum_list_row` use C stride `c_words * 8`
    against internal stride `enum_info_ty(...).qwords * 8`, and the
    four-argument dispatch contract (`r8`/`rdx` bases plus saved-slot names)
    is shared by extern args/returns, export wrapper args/returns, option/
    result side conversions, and list rows.
  - D433 extends nested `Option`/`Result` compositions to scalar/affine user
    structs and structural tuples as standalone values, list rows, and
    extern/export signatures. `abi.rs`/`machine_ir.rs` admit `Ty::Struct`/
    `Ty::Tuple` leaves with `c_abi_struct_payload_c_words`/
    `c_abi_tuple_payload_c_words`, `side_contains_affine` treats affine
    structs/tuples as owning, LLVM tags struct/tuple leaves
    (`Struct_<Name>`, `Tuple_<arity>`, `ATuple_<words>`) and branches forward
    conversions when a side contains an affine struct/tuple, and owned
    `x86_64.rs` routes struct/tuple leaves through
    `emit_struct_side_from_c`/`to_c` and `emit_tuple_side_from_c`/`to_c` with
    per-depth temp slots while `c_abi_enum_option_ty`/`c_abi_enum_result_ty`
    keep excluding top-level struct/tuple option/result classes.
  - D436 extends scalar-payload user enums to nested scalar user struct,
    scalar structural tuple, and fixed-width scalar vector variant fields
    (`1 <= N <= 16`). `abi.rs`/`machine_ir.rs` validate variant fields with
    `is_c_abi_scalar_struct_field_type` and size `max_fields` by summing
    per-field leaf counts; LLVM flattens/rebuilds variant fields recursively
    through `emit_cabi_scalar_struct_field_words`/
    `emit_octo_scalar_struct_field_from_words` and recurses the
    struct/tuple/vector collectors through enum variant fields; owned
    `x86_64.rs` normalizes wide rows by per-variant leaf `Bool` flags
    (`c_abi_scalar_user_enum_variant_leaf_bools`) and narrow paths by the
    single leaf flag. Internal payload qword order equals flattened C leaf
    order.
  - D437 extends affine-payload user enums to nested scalar user struct,
    scalar structural tuple, and fixed-width scalar vector variant fields
    alongside `Str` fields (`1 <= N <= 16`). `abi.rs`/`machine_ir.rs` accept
    each variant field as `Str` or `is_c_abi_scalar_struct_field_type` with at
    least one `Str` field somewhere, and row widths sum per-field words
    (`Str` two, scalar fields their leaf count) for
    `(1 + max_payload).max(3)`; LLVM flattens/rebuilds nested fields through
    `emit_cabi_scalar_struct_field_words`/
    `emit_octo_scalar_struct_field_from_words` and recurses the
    struct/tuple/vector collectors through affine enum variant fields. Owned
    `x86_64.rs` mirrors the field predicate/width, copies and normalizes
    flattened leaf words via the shared scalar leaf `Bool` helpers, and
    export wrappers rebase `enum_temp_base` to `conv_base + 8 * conv_depth`
    with `32 * (enum_depth + 1)` extra frame bytes to avoid spill overwrites.
    Internal payload qword order equals flattened C leaf order.
  - D438 extends affine user structs to nested scalar user struct, scalar
    structural tuple, and fixed-width scalar vector fields alongside `Str`
    fields (`1 <= N <= 16`). `abi.rs`/`machine_ir.rs` accept each field as
    `Str` or `is_c_abi_scalar_struct_field_type` with at least one `Str` field,
    and row widths sum per-field words (`Str` two, scalar fields their leaf
    count) for `max(3, words)`; LLVM flattens/rebuilds nested fields through
    `emit_cabi_scalar_struct_field_words`/
    `emit_octo_scalar_struct_field_from_words` and recurses the
    struct/tuple/vector collectors through affine struct fields. Owned
    `x86_64.rs` mirrors the field predicate/width and copies/normalizes
    flattened leaf words at struct layout offsets via the shared scalar leaf
    `Bool` helpers; `c_abi_large_bytes_with_defs` reports the affine struct row
    width. Internal layout keeps nested scalar leaves contiguous in qword
    order.
  - D439 extends affine structural tuples to nested scalar user struct, scalar
    structural tuple, and fixed-width scalar vector elements alongside `Str`
    elements (`1 <= N <= 16`). `abi.rs`/`machine_ir.rs` accept each element as
    `Int`/`Bool`/`Str`, a scalar aggregate leaf type, or a nested affine tuple
    with at least one `Str` leaf and at least two elements, and `c_abi_tuple_c_words`
    sums per-element words (`Str` two, scalar struct its leaf count, vector its
    lanes, nested tuple recursive) with `defs` threaded through the tuple/option/
    result/affine-enum payload sizers; `c_abi_large_bytes_with_defs` reports the
    affine tuple row width. LLVM threads `defs` into the tuple row helpers,
    recurses the struct/tuple/vector collectors into affine tuple elements, and
    flattens/rebuilds nested scalar aggregate elements through
    `emit_cabi_scalar_struct_field_words`/`emit_octo_scalar_struct_field_from_words`;
    owned `x86_64.rs` copies/normalizes flattened leaf words at tuple layout
    offsets via `emit_scalar_agg_row_at` (structure-aware staging since D447).
    Internal layout keeps
    nested scalar element leaves contiguous in qword order.
  - D440 extends affine user structs to nested affine structural tuple fields
    alongside scalar aggregate and `Str` fields. Both `abi.rs` and the owned
    `x86_64.rs` predicate/width helpers accept an affine tuple field whose
    `c_abi_tuple_c_words` is defined and require at least one `Str` leaf
    recursively; `c_abi_affine_struct_c_words` sums per-field words (`Str` two,
    scalar aggregate leaf count, affine tuple recursive row words) and
    `collect_c_abi_affine_tuples` recurses through affine struct fields and
    nested tuple elements so every `%T.CTupleAffine<W>` type is emitted. LLVM
    converts tuple fields with `emit_cabi_affine_tuple_from_octo`/
    `emit_octo_affine_tuple_from_cabi`, and owned `x86_64.rs` uses the
    offset-aware `emit_c_affine_tuple_row_at`/
    `emit_internal_affine_tuple_row_padded_at` helpers.
  - D441 extends affine-payload user enums to nested affine structural tuple
    variant fields alongside scalar aggregate and `Str` fields. Both `abi.rs`
    and the owned `x86_64.rs` predicate/width helpers accept an affine tuple
    field whose `c_abi_tuple_c_words` is defined and require at least one
    `Str` leaf recursively; `c_abi_affine_user_enum_c_words` sums per-field
    words (`Str` two, scalar aggregate leaf count, affine tuple recursive row
    words) and `collect_c_abi_affine_tuples` recurses through enum variant
    fields so every `%T.CTupleAffine<W>` type is emitted. LLVM converts tuple
    fields with `emit_cabi_affine_tuple_from_octo`/
    `emit_octo_affine_tuple_from_cabi`, and owned `x86_64.rs` uses the
    offset-aware `emit_c_affine_tuple_row_at`/
    `emit_internal_affine_tuple_row_padded_at` helpers inside the enum case
    bodies.
  - D442 extends affine user structs and affine-payload user enums to nested
    affine user struct and affine-payload user enum fields alongside scalar
    aggregate, affine tuple, and `Str` fields. Both `abi.rs` and owned
    `x86_64.rs` predicate/width helpers accept nested affine struct/enum fields
    and sum their recursive C row words (`abi.rs` predicates use a per-call
    visited set so recursive type definitions fail classification instead of
    looping); `machine_ir.rs` mirrors the predicates. LLVM converts nested
    fields with `emit_cabi_affine_struct_from_octo`/
    `emit_cabi_affine_user_enum_variant_words` and splices flattened words,
    rebuilds via `emit_build_cabi_flat_row` and the affine struct/enum reverse
    helpers, and recurses `collect_affine_user_enum_uses`/
    `collect_c_abi_affine_structs`. Owned `x86_64.rs` converts nested fields
    with the offset-aware `emit_c_affine_struct_row_at` and
    `emit_c_affine_user_enum_dispatch_at` helpers (and internal padded
    counterparts). `Option`/`Result`/list and scalar-payload user-enum fields
    remain rejected, and affine user structs remain rejected inside affine
    structural tuples.
  - D443 extends affine structural tuples to affine user struct and
    affine-payload user enum elements. `abi.rs` `c_abi_tuple_c_words` delegates
    to a visited-set `_inner` helper that sums affine struct/enum element row
    words, treats affine struct/enum elements as possible `Str` carriers, and
    requires a recursive `Str` leaf (`c_abi_affine_tuple_has_str_inner`);
    tuple arms of the affine field predicates require
    `is_c_abi_affine_tuple_type(ty) && c_abi_tuple_c_words(...).is_some()` so
    scalar tuples inside scalar structs stay scalar. `machine_ir.rs` and
    `resolve.rs` mirror the profile and hints. LLVM recurses both collectors
    through affine tuple elements and converts struct/enum elements via the
    affine struct/enum helpers (`emit_cabi_affine_struct_from_octo`/
    `emit_cabi_affine_user_enum_from_octo` and reverse). Owned `x86_64.rs`
    adds affine struct/enum arms to `emit_c_affine_tuple_row_at` and
    `emit_internal_affine_tuple_row_padded_at`, and its enum internal-to-C
    `Str` clone path loads pointer/length into `r9`/`r10` and saves base
    registers before `rdi`/`rsi` calls (D443 fix). Scalar-payload user enums
    and `Option`/`Result`/`List` elements remain rejected.
  - D444 admits scalar-payload user enums as affine user struct fields,
    affine-payload user enum variant fields, and affine structural tuple
    elements. `abi.rs` accepts scalar enums in the affine field/element
    predicates and adds `max(2, 1 + max_fields)` scalar enum row words to
    affine struct/enum/tuple C row widths; scalar enums remain non-`Str`
    carriers. `machine_ir.rs` and `resolve.rs` mirror the profile and hints.
    LLVM recurses `collect_scalar_user_enum_uses` through those fields and
    converts with `emit_cabi_scalar_user_enum_field_words`/
    `emit_octo_scalar_user_enum_from_words` (tag and `Bool` normalization,
    zeroed inactive words). Owned `x86_64.rs` mirrors acceptance in its local
    predicates and widths and converts nested scalar enums with
    `emit_nested_scalar_user_enum_row_at`, using only `r9`/`r11` scratch so
    nested base registers survive.
  - D445 admits fixed-width scalar vectors (`Vector[Int|Bool, N]`, `1 <= N <= 16`)
    as scalar structural tuple elements. `abi.rs` `is_c_abi_scalar_tuple_type`
    accepts vector elements and `c_abi_scalar_tuple_arity` adds one word per
    vector lane (the test-only `c_abi_scalar_tuple_bool_leaves` marks Bool
    lanes); `machine_ir.rs` and `resolve.rs` mirror the profile
    and hints. LLVM converts vector elements via
    `emit_cabi_scalar_vector_from_octo`/`emit_octo_scalar_vector_from_words`,
    extracts lanes with `emit_extract_cabi_flat_word`, and recurses
    `collect_c_abi_scalar_vectors` through scalar tuples. Owned `x86_64.rs`
    needs no D445-specific row arm because vectors are inline qword lanes.
  - D446 admits scalar user structs (D435 profile: non-empty `Int`/`Bool`,
    nested scalar user struct, scalar structural tuple, fixed-width scalar
    vector fields) as elements of scalar structural tuples in standalone,
    list-element, and `Option`/`Result` payload/row C-ABI positions. `abi.rs`
    validates struct elements with profile-aware
    `is_c_abi_scalar_tuple_type_with_defs`, makes `is_c_abi_affine_tuple_type`
    require a real recursive `Str` leaf (taking `TypeDefs`), and adds flattened
    struct leaf counts to `c_abi_scalar_tuple_arity` (the flat
    `c_abi_scalar_tuple_bool_leaves` descriptor remains test-only);
    `machine_ir.rs`, `resolve.rs`, and owned
    `x86_64.rs` mirror the profile and thread `defs`. LLVM converts struct
    elements through `emit_cabi_scalar_struct_from_octo`/
    `emit_octo_scalar_struct_from_cabi` with flat-word extract/build and
    recurses `collect_c_abi_scalar_structs` through scalar tuples.
  - D447 admits scalar-payload user enums (D343/D418/D436 profile: variant
    fields each `Int`, `Bool`, nested scalar user struct, scalar structural
    tuple, fixed-width scalar vector, or scalar-payload user enum with at least
    one variant and no by-value cycle) as scalar user struct fields, scalar
    structural tuple elements, and scalar-payload user enum variant fields in
    standalone, list-element, and `Option`/`Result` payload/row C-ABI
    positions. Embedded width is the internal layout width `1 + max_fields`
    (`c_abi_scalar_user_enum_leaf_words` in `abi.rs`,
    `c_abi_scalar_user_enum_leaf_qwords` in `x86_64.rs`) while standalone
    scalar user enum C rows keep the padded `max(2, 1 + max_fields)` width and
    D444 affine aggregates keep embedding that padded width; LLVM
    `emit_cabi_scalar_struct_field_words` emits exactly the embedded leaf words
    for an enum field. Owned `x86_64.rs` replaces flat `Bool`-leaf flag lists
    with structure-aware scalar aggregate staging (`scalar_temp_slot` 0..3,
    `emit_scalar_agg_row_at`, `emit_gp_agg_norm`, `emit_legacy_payload_norm_to`,
    and `emit_scalar_user_enum_payload`); `abi.rs` keeps the three flat
    `Bool`-leaf descriptors test-only.
  - D455 admits `Option[List[T]]` composite sides over C-ABI-safe list
    elements inside nested enum-shaped `Option`/`Result` rows, with a
    two-word list payload (`c_abi_enum_payload_c_words`/`_qwords` width 2),
    recursive `c_abi_uses_list`/affine-side detection, and
    `cabi_enum_payload_type_tag` naming `List_<elem>`. LLVM C-to-internal
    enum conversion branches on affine-containing
    sides and converts only the active side with zeroed inactive payloads;
    list↔enum helpers delegate to `emit_clist_from_words` plus
    `emit_octo_list_from_cabi`. Owned export wrappers initialize
    `conv_temp_base`, and list conversion depth is threaded through
    `emit_enum_side_from_c`/`emit_enum_side_to_c` and row wrappers; D453's
    direct-`Str` row widening becomes affine-side row widening. Wasm32 keeps
    flattened two-word list payloads with padded strides; 18 `wasm_d455_*`
    exports cover echo/make and list rows with refreshed snapshots.
  - D456 extends composite sides from `Option[List[T]]` to bare `List[T]`
    over C-ABI-safe list elements (`Result[List[Int], Str]` and
    `Result[List[Str], List[Int]]` at 3 words,
    `Option[Result[List[Int], Str]]` and `Result[Option[Str], List[Int]]` at
    4 words, `Option[Result[List[Str], Option[List[Int]]]]` at 5 words) by
    adding `Ty::List`/`Type::List` arms to the composite-side and scalar-enum
    payload predicates with the same two-word `{ptr, len}` payload and
    existing list↔enum conversions; 14 `wasm_d456_*` exports cover echo/make
    and list rows with refreshed snapshots.
  - D453 lifts the D452 class restriction on nested `Str`-bearing `Result`
    compositions: any pair of safe composite sides forms a generic
    `EnumResult` (including direct `Str` sides and depth-two-through-
    sixty-three affine `Str` option-chain sides), so
    `Option[Result[Option[Option[Str]], Str]]` (6 words),
    `Result[Option[Option[Str]], Option[Option[Str]]]` (5 words),
    `Option[Option[Result[Option[Option[Option[Str]]], Int]]]` (8 words),
    `Result[Shape, Str]`, `Result[Rec, Str]`, and
    `Result[Vector[Int, 4], Str]` (5 words) all use generic
    `%T.COptionEnum_<...>`/`%T.CResultEnum_<Ok>_<Err>` rows. Keep
    dedicated `StrResult`/`MixedStrResult`/`OptionStrResult` precedence;
    exclude `is_nested_str_option_shape`/`is_c_abi_nested_str_option` from
    generic `Option` payload wrapping so depth-64 chains stay rejected; owned
    `c_abi_enum_result_wide` must route direct `Str` sides to the generic wide
    path even at three words (the narrow path's `emit_user_enum_normalize`
    only handles scalar enums/`Int`/`Bool`). LLVM nested `Option` conversion
    builds internal `None` directly with single-path
    `emit_internal_none_str_option` so deep chains stay linear. Wasm32 keeps
    flattened rows and padded list strides with 5 added `wasm_d453_*` exports.
  - D452 admits nested enum-shaped `Option`/`Result` C-ABI compositions over
    direct `Str` and `Option[Str]` payload sides (standalone values and list
    rows), including `Option[Option[Result[Str, Str]]]`/
    `Option[Option[Result[Int, Str]]]` (5 words),
    `Option[Option[Result[Option[Str], Str]]]` (6 words),
    `Option[Result[Option[Str], Int]]`, and
    `Option[Result[Result[Int, Str], Result[Int, Str]]]`. `abi.rs` and
    `machine_ir.rs` admit a plain `Str` as a two-word side and depth-one
    `Option[Str]` as an option side; D452 initially restricted nested
    `Result` sides with a direct `Str` side to the dedicated
    `StrResult`/`MixedStrResult`/`OptionStrResult` classes, which D453 lifted.
    `OptionStrResult` class arms precede generic `EnumOption`/`EnumResult`
    arms. LLVM reuses the `CStr`/`COptionStr` word helpers in
    `emit_cabi_enum_side_words_from_octo` and
    `emit_octo_enum_side_from_words`; owned `emit_enum_side_from_c`/
    `emit_enum_side_to_c` special-case nested `OptionStrResult` sides with
    `{res_tag, opt_tag, ptr, len}` layout, option-tag canonicalization,
    ownership transfer/clone, and trailing zeroing. Resolver list-element
    admission flows through the same safe enum payload predicates, and wasm32
    exposes 5-word/6-word flattened rows plus padded list strides.
  - D435 extends scalar user structs to nested scalar user struct, scalar
    structural tuple, and fixed-width scalar vector fields (`1 <= N <= 16`).
    `abi.rs` adds leaf-count descriptors
    (`is_c_abi_scalar_struct_field_type`, `c_abi_scalar_struct_*_leaf_count`,
    `c_abi_scalar_struct_row_c_words`, `_type_passing`, `_type_is_memory`) and
    re-keys `c_abi_scalar_struct_c_words`/`_passing`/`_is_memory` on leaf
    count; `machine_ir.rs` mirrors the nested field predicate. LLVM emits
    `max(2, leaf_count)`-word `%T.CStruct_<Name>` rows and recurses field
    conversions through the scalar tuple and vector row helpers while the
    collectors recurse into struct fields for named tuple/vector rows; owned
    `x86_64.rs` normalizes leaves at matching offsets with a leaf `Bool` flag
    vector and leaf-count list strides. Leaf order is depth-first and matches
    both internal layouts.
  - D434 extends nested enum-shaped `Option`/`Result` compositions to
    fixed-width scalar vector leaves `Vector[Int|Bool, N]` (`1 <= N <= 16`) as
    standalone values, list rows, and extern/export signatures.
    `abi.rs`/`machine_ir.rs` admit `Ty::Vector(..)` with
    `is_c_abi_scalar_vector_type` and size vector leaves through
    `c_abi_scalar_vector_payload_c_words(lanes) = max(lanes, 2)`; named C rows
    tag vector leaves `Vector_<N>` while scalar vectors stay Copy so nested
    ownership depends only on affine leaves. LLVM forward conversions reuse
    the scalar-vector/vector-option/vector-result helpers and pad vector words
    to the side C capacity, reverse conversions rebuild vectors from the
    first `lanes` words, and owned `emit_enum_side_from_c`/`to_c` copy lanes,
    normalize `Bool` lanes, and zero-fill `lanes..pad_words`.
    `c_abi_enum_option_ty`/`c_abi_enum_result_ty` keep excluding top-level
    vector payload/result classes so the dedicated D421 vector paths remain
    unchanged.
  - D432 admits nested enum-shaped `Option`/`Result` compositions whose
    leaves are plain `Int`/`Bool`, scalar-payload user enums, or affine-payload
    user enums, standalone and as list rows. `abi.rs`/
    `machine_ir.rs` recurse the nested option/composite side predicates and
    ownership (`side_contains_affine` makes any nested composition containing
    an affine user enum non-Copy owned/caller-owned);
    `c_abi_enum_payload_c_words` recurses as `1 + max(side C words)` and
    nested C rows are tagged recursively (`%T.COptionEnum_Option_<Name>`,
    `%T.CResultEnum_<Ok>_<Err>`) while internal rows recurse via
    `enum_info_ty`. LLVM forward conversions branch with `cond_br` whenever a
    side contains an affine enum anywhere
    (`enum_payload_side_contains_affine`); reverse conversions stay
    branchless. Owned `x86_64.rs` uses generic directional
    `emit_enum_side_from_c`/`emit_enum_side_to_c` with compile-time offsets,
    per-depth temp slots, `pad_words - 1` recursion, scalar-enum
    `emit_wide_scalar_user_enum_row_at` normalization and zeroing from
    `1 + max_fields`, and affine-enum dispatch saving/restoring `rdi`/`rsi`;
    `from_c` writes internal capacity and ignores extra C padding while `to_c`
    writes C capacity and zero-fills. Wide standalone/export/extern/list-row
    conversions route through `emit_enum_option_row_from_c`/`to_c` and
    `emit_enum_result_row_from_c`/`to_c`, extern wide returns copy C scratch
    rows before converting, and `type_scratch_qwords`/`max_temp_depth` cover
    recursive widths and extern signature types. Wasm32 exposes nested rows
    as out buffers plus flattened row-word `i64` arguments and padded C list
    strides against internal layout strides.
  - pinned native Rust ABI: `extern "Rust":` / `export "Rust"` and
    `build --rust-crate` generated Rust crates (D026–D028), pinned to the
    measured `rust-1.96.0-x86_64-unknown-linux-gnu` profile (no aggregates or
    owned `Str` returns on the native ABI; C ABI remains the stable boundary).
  Library mode keeps octo internals `internal` and emits no `@main`; Rust
  `std` hosts link octo libraries plus one host-compatible runtime archive
  (never the full runtime). Callbacks, threads, and manifest-driven Cargo
  automation are deferred.
  - freestanding wasm32 library module: `--library --target
    wasm32-unknown-unknown` on `build`/`emit`, `export "C"` only (exactly one
    C export required; `extern` declarations, `export "Rust"`, `--link`, and
    `--rust-crate` rejected), `"wasm-export-name"` + `@llvm.used` exports,
    memory + `octo_alloc`/`octo_free`/`octo_runtime_finish` exported, and
    the zero-import `#![no_std]` runtime in `crates/runtime/src/wasm.rs`
    (D029). That runtime is compiled by `build.rs` with
    `rustc --target wasm32-unknown-unknown -C panic=abort`, so the compiler
    build requires the `wasm32-unknown-unknown` rustup target; runtime C ABI
    lengths must stay `i64` to match the IR declarations. Native IR snapshots
    must stay unchanged (wasm attributes/`@llvm.used` are gated on
    `Target::Wasm32`). Freestanding wasm has no stdout: `octo_print*` and
    `octo_abort` trap via `unreachable`.
## Toolchain

- `rust-toolchain.toml`: Rust 1.96.0.
- Reference backend: `/usr/bin/clang-19`. Also available:
  `/usr/lib/llvm-19/bin/{clang,llc,opt,wasm-ld}`.
- The compiler driver resolves Clang in this order: `OCTO_CLANG` environment
  variable, then `clang-19`, then a clear diagnostic. Never silently fall back
  to `clang` 10 on this host.
- llvm-19 is the pinned reference. Newer LLVM versions are tested through the
  same textual-IR tests; upgrading is a driver change, not a compiler rewrite.
- Clang/LLVM CI matrix (D035): `scripts/ci.sh [clang ...]` is the local gate
  (`cargo fmt --all -- --check`, then `OCTO_CLANG=<clang> cargo test
  --workspace` per executable, default `clang-19`);
  `.github/workflows/ci.yml` runs the same gate on Ubuntu 24.04 with Clang
  19/20/23 from `apt.llvm.org/noble` plus `lld-<N>`, Rust 1.96.0 with the
  wasm target, and Node 22. Every CLI test helper must keep inheriting
  `OCTO_CLANG` (never remove it) so each matrix leg exercises the selected
  compiler; `OCTO_RUNTIME` stays removed. Measured legs and the honest
  "workflow not run on GitHub" note are in `docs/ci-matrix.md` and D035.
- `clang-19 --target=wasm32-unknown-unknown` drives `wasm-ld`; the
  `wasm32-unknown-unknown` Rust target must be installed for `build.rs` to
  compile the freestanding wasm runtime (D029). Node 22 is the wasm host used
  by tests/examples (`tests/wasm/host.mjs`, `examples/wasm_host.mjs`).
- Native `build`/`run` without `--link` use a warm executable cache (D030)
  keyed by IR, Clang path/version, runtime digest, and compile flags; entries
  live under `$XDG_CACHE_HOME/octo` or `$HOME/.cache/octo`. `OCTO_CACHE=0`
  disables the cache, `OCTO_CACHE_DIR` overrides the directory (empty is an
  error), and tests should isolate caches with `OCTO_CACHE_DIR`. `--link`
  builds bypass the cache; D134 caches native static-library archives
  (`lib-<digest>`, keyed by IR, Clang path/version, `ar` path/version, and
  flags), freestanding wasm library modules (`wasm-<digest>`, keyed by target
  triple, IR, Clang path/version, embedded wasm runtime digest, flags, and
  runtime export symbols), and generated `--rust-crate` archives (library
  cache). `crates/compiler/build.rs` exposes the embedded runtime digests as
  `OCTO_RUNTIME_DIGEST` and `OCTO_WASM_RUNTIME_DIGEST`; keep its digest
  helper in sync with `driver::cache_digest`.
- Record development-loop timings with
  `cargo test -p octo-cli --test baseline -- --ignored --nocapture` and
  append dated results to `docs/benchmarks.md`; the harness makes no timing
  assertions and no performance budgets are enforced. Compiler phase timings
  are printed to stderr by `octo check|emit --self-profile` and can be saved
  and compared with `octo-dev bench save|compare` (host/toolchain context is
  always recorded; no test asserts timings) (D386).
- `octo test <file> [-k <text>] [--list] [--native]` (D031/D397): `-k` is a
  case-sensitive substring filter on test names applied to both running and
  listing; `--list` prints matching names one per line in declaration order
  with no summary; a filter matching zero tests exits 2 with an explicit error
  on stderr and empty stdout; usage errors (including duplicate `--native`)
  exit 2; `--native` runs each selected test as a separate uncached native
  executable with `Program::main` set to that test's function on the selected
  `OCTO_BACKEND` (LLVM or owned), discards body stdout like the interpreter,
  maps nonempty stderr/nonzero exit to `FAILED: <trimmed stderr>`, and keeps
  the interpreter's status/summary lines and exit codes. Keep this behavior
  stable unless a new decision extends it (no regex/tags/seeds/parallelism
  yet).

- **Observability contract (D409):** runtime failures and contract checks use the shared `trap.rs` source-located message `<source>:<line>:<col>: runtime error: <description>` identically across interpreter, LLVM, and owned output; keep run-corpus `expected.stderr` parity green. DWARF line tables, `.loc` records, local/struct debug info, and build-id artifacts are deferred until an S6 flip decision; do not add them to only one backend. V3 mask/EVL remains deferred per D279/D409.
