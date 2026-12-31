//! Opt-in owned x86-64 backend selection tests (D283).
//!
//! `OCTO_BACKEND=owned` selects the S3 owned slice for native `build`/`run`;
//! unsupported constructs and flag combinations report explicit diagnostics
//! and never fall back to LLVM. Unset/`llvm` preserves the default pipeline.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root exists")
}

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "octo-backend-{label}-{}-{counter}",
            std::process::id()
        ));
        fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn octo(backend: Option<&str>) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_octo"));
    command.current_dir(repo_root());
    command.env_remove("OCTO_RUNTIME");
    command.env_remove("OCTO_BACKEND");
    command.env("OCTO_CACHE", "0");
    if let Some(value) = backend {
        command.env("OCTO_BACKEND", value);
    }
    command
}

fn run(backend: Option<&str>, args: &[&str]) -> Output {
    octo(backend).args(args).output().expect("octo starts")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// Write the host-linked runtime archive used by owned/LLVM static-library
/// differential hosts (D375).
fn host_runtime(temp: &TempDir) -> PathBuf {
    let runtime = temp.path().join("libocto_runtime_host.a");
    let build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        build.status.success(),
        "host runtime write failed: {}",
        stderr(&build)
    );
    runtime
}

/// Compile a Rust host fixture against an octo static library and the host
/// runtime, returning the runnable host path (D375).
fn compile_host_exe(host_source: &Path, temp: &TempDir, library: &str, name: &str) -> PathBuf {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let exe = temp.path().join(name);
    let compile = Command::new(&rustc)
        .args(["--edition=2024", "-C", "opt-level=2"])
        .arg(host_source)
        .arg("-L")
        .arg(format!("native={}", temp.path().display()))
        .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
        .arg(&exe)
        .output()
        .expect("rustc starts");
    assert!(
        compile.status.success(),
        "host compile failed for {library}: {}",
        stderr(&compile)
    );
    exe
}

/// Compile a Rust cdylib bridge fixture for `extern "C"` differential tests
/// (D375).
fn compile_bridge_cdylib(bridge_source: &Path, bridge: &Path) {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(bridge)
        .arg(bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
}

#[test]
fn owned_run_and_build_match_llvm_output() {
    let temp = TempDir::new("parity");
    for fixture in [
        "tests/run/hello/input.octo",
        "tests/run/const_values/input.octo",
        "tests/run/module_reexport/input.octo",
        "tests/run/modules_public/input.octo",
        "tests/run/operator_reverse/input.octo",
        "tests/run/reverse_inplace/input.octo",
        "tests/run/associated_functions/input.octo",
        "tests/run/compound_reverse/input.octo",
        "tests/run/module_alias_access/input.octo",
        "tests/run/operator_compound/input.octo",
        "tests/run/operator_compound_fallback/input.octo",
        "tests/run/forward_boolean_short_circuit/input.octo",
        "tests/run/generic_operators/input.octo",
        "tests/run/operator_boolean/input.octo",
        "tests/run/operator_overloading/input.octo",
        "tests/run/operator_reverse_boolean/input.octo",
        "tests/run/reverse_boolean_ref_short_circuit/input.octo",
        "tests/run/reverse_boolean_short_circuit/input.octo",
        "tests/run/vector_index_trap_bounds/input.octo",
        "tests/run/vector_lane_assign_trap_bounds/input.octo",
        "tests/run/vector_len_reduce_run/input.octo",
        "tests/run/vector_min_max_reverse_run/input.octo",
        "tests/run/vector_print_run/input.octo",
        "tests/run/vector_trap_div/input.octo",
        "tests/run/vector_trap_lane/input.octo",
        "tests/run/vector_trap_overflow/input.octo",
        "tests/run/vector_trap_reduce_overflow/input.octo",
        "tests/run/vector_trap_with_lane/input.octo",
        "tests/run/tuples/input.octo",
        "tests/run/tuple_equality/input.octo",
        "tests/run/tuple_ordering/input.octo",
        "tests/run/tuple_destructure/input.octo",
        "tests/run/match_tuple/input.octo",
        "tests/run/match_tuple_guard/input.octo",
        "tests/run/enum_methods/input.octo",
        "tests/run/methods/input.octo",
        "tests/run/generic_type_args_run/input.octo",
        "tests/run/generic_methods_run/input.octo",
        "tests/run/swap/input.octo",
        "tests/run/place_assign/input.octo",
        "tests/run/compound_assign/input.octo",
        "tests/run/custom_index/input.octo",
        "tests/run/parallel_map_run/input.octo",
        "tests/run/parallel_map_ctx_run/input.octo",
        "tests/run/parallel_map_trap_large/input.octo",
        "tests/run/parallel_map_trap_negative/input.octo",
        "tests/run/parallel_map_trap_worker/input.octo",
        "tests/run/parallel_assign/input.octo",
        "tests/run/generic_modules/input.octo",
        "tests/run/generic_functions/input.octo",
        "tests/run/match_enum_tuple_pattern/input.octo",
        "tests/run/generic_adts/input.octo",
        "tests/run/place_compound/input.octo",
        "tests/run/vector_run/input.octo",
        "tests/run/vector_index_run/input.octo",
        "tests/run/vector_lane_assign_run/input.octo",
        "tests/run/affine_match_loop_views/input.octo",
    ] {
        let llvm = run(None, &["run", fixture]);
        let owned = run(Some("owned"), &["run", fixture]);
        assert_eq!(
            stdout(&owned),
            stdout(&llvm),
            "stdout mismatch for {fixture}"
        );
        assert_eq!(
            stderr(&owned),
            stderr(&llvm),
            "stderr mismatch for {fixture}"
        );
        assert_eq!(
            owned.status.code(),
            llvm.status.code(),
            "exit mismatch for {fixture}"
        );
    }

    let output = temp.path().join("hello-owned");
    let output_str = output.to_str().expect("utf-8 path");
    let build = octo(Some("owned"))
        .args(["build", "tests/run/hello/input.octo", "-o", output_str])
        .output()
        .expect("octo build starts");
    assert!(
        build.status.success(),
        "owned build failed: {}",
        stderr(&build)
    );
    let built = Command::new(&output)
        .output()
        .expect("built executable runs");
    assert_eq!(built.status.code(), Some(0));
    assert_eq!(stdout(&built), "hello\n");
}

#[test]
fn owned_string_values_match_llvm_output() {
    let temp = TempDir::new("strings");
    let source = temp.path().join("strings.octo");
    fs::write(
        &source,
        "def pair(a: Str, b: Str, n: Int) -> Str:\n    r: Str = a + b\n    if n > 0:\n        r += \"!\"\n    return r\n\ndef echo(s: Str) -> Str:\n    return s.clone()\n\ndef main():\n    s: Str = \"\"\n    for i in 0..3:\n        s = s + \"ab\"\n        t: Str = s.clone()\n        if i % 2 == 0:\n            s += \"c\"\n        print(len(t) == len(s))\n        print(t == s)\n        print(t != s)\n    print(s)\n    print(pair(\"x\", \"y\", 1))\n    print(pair(\"\", \"\", 0))\n    print(echo(\"keep\"))\n    print(s == \"abcababc\")\n",
    )
    .expect("write string fixture");
    let source = source.to_str().expect("utf-8 path");

    let llvm = run(None, &["run", source]);
    let owned = run(Some("owned"), &["run", source]);
    assert_eq!(owned.status.code(), llvm.status.code(), "exit mismatch");
    assert_eq!(stdout(&owned), stdout(&llvm), "stdout mismatch");
    assert_eq!(stderr(&owned), stderr(&llvm), "stderr mismatch");
    assert!(stdout(&llvm).contains("xy!"));

    let output = temp.path().join("strings-owned");
    let output_str = output.to_str().expect("utf-8 path");
    let build = octo(Some("owned"))
        .args(["build", source, "-o", output_str])
        .output()
        .expect("octo build starts");
    assert!(
        build.status.success(),
        "owned build failed: {}",
        stderr(&build)
    );
    let built = Command::new(&output)
        .output()
        .expect("built executable runs");
    assert_eq!(built.status.code(), Some(0));
    assert_eq!(stdout(&built), stdout(&llvm));
}

#[test]
fn owned_copy_structs_and_refs_match_llvm_output() {
    let temp = TempDir::new("structs");
    let source = temp.path().join("structs.octo");
    fs::write(
        &source,
        "struct Bag:\n    n: Int\n\nstruct Pair:\n    a: Int\n    b: Int\n\ndef make(n: Int) -> Bag:\n    return Bag(n)\n\ndef bump(x: mut ref Int) -> Int:\n    x += 1\n    return x\n\ndef Pair.total(self: ref Pair) -> Int:\n    return self.a + self.b\n\ndef Pair.scale(self: mut ref Pair, k: Int):\n    self.a += k\n    self.b = self.a + k\n\ndef main():\n    n: Int = 2\n    print(bump(n))\n    print(n)\n    b: Bag = make(4)\n    print(b.n)\n    p: Pair = Pair(4, 5)\n    print(p.total())\n    p.scale(3)\n    print(p.a)\n    print(p.b)\n",
    )
    .expect("write struct fixture");
    let source = source.to_str().expect("utf-8 path");

    let llvm = run(None, &["run", source]);
    let owned = run(Some("owned"), &["run", source]);
    assert_eq!(owned.status.code(), llvm.status.code(), "exit mismatch");
    assert_eq!(stdout(&owned), stdout(&llvm), "stdout mismatch");
    assert_eq!(stderr(&owned), stderr(&llvm), "stderr mismatch");
    assert_eq!(stdout(&llvm), "3\n3\n4\n9\n7\n10\n");

    let output = temp.path().join("structs-owned");
    let output_str = output.to_str().expect("utf-8 path");
    let build = octo(Some("owned"))
        .args(["build", source, "-o", output_str])
        .output()
        .expect("octo build starts");
    assert!(
        build.status.success(),
        "owned build failed: {}",
        stderr(&build)
    );
    let built = Command::new(&output)
        .output()
        .expect("built executable runs");
    assert_eq!(built.status.code(), Some(0));
    assert_eq!(stdout(&built), stdout(&llvm));
}

#[test]
fn owned_wide_enums_copy_aggregate_loops_and_swaps_match_llvm_output() {
    let temp = TempDir::new("wide-aggregates");
    let source = temp.path().join("wide_aggregates.octo");
    fs::write(
        &source,
        "struct CP:\n    a: Int\n    b: Bool\n\nstruct AP:\n    s: Str\n    n: Int\n\nenum Wide:\n    Five(Int, Bool, Int, Int, Bool)\n    Pair(Int, CP)\n    Empty\n\nenum CopyE:\n    A(Int, Bool, Int, Int, Bool, Int, Bool, Int)\n    B\n\ndef main():\n    w = Wide.Five(1, True, 3, 4, False)\n    match w:\n        case Wide.Five(a, b, c, d, e):\n            print(a + c + d)\n            print(b)\n            print(e)\n        case Wide.Pair(x, p):\n            print(p.a)\n        case Wide.Empty:\n            print(-1)\n    e2 = CopyE.A(1, False, 3, 4, True, 6, False, 8)\n    match e2:\n        case CopyE.A(a, b, c, d, e, f, g, h):\n            print(a + c + d + f + h)\n        case CopyE.B:\n            print(0)\n    cps: List[CP] = [CP(1, True), CP(2, False)]\n    for q in cps:\n        print(q.a)\n    vs: List[Vector[Int, 2]] = [[1, 2], [3, 4]]\n    for v in vs:\n        print(v[0] + v[1])\n    ts: List[(Int, Bool)] = [(5, True), (6, False)]\n    for t in ts:\n        print(t.0)\n    es: List[Wide] = [Wide.Five(9, True, 8, 7, False), Wide.Empty]\n    for x in es:\n        match x:\n            case Wide.Five(a, b, c, d, e):\n                print(a + c + d)\n            case Wide.Pair(x, p):\n                print(p.a)\n            case Wide.Empty:\n                print(-1)\n    v1: Vector[Int, 2] = [1, 2]\n    v2: Vector[Int, 2] = [3, 4]\n    v1, v2 = v2, v1\n    print(v1[0] + v1[1])\n    t1: (Int, Bool) = (1, True)\n    t2: (Int, Bool) = (2, False)\n    t1, t2 = t2, t1\n    print(t1.0)\n    print(t1.1)\n    p1 = AP(\"a\" + \"b\", 1)\n    p2 = AP(\"c\" + \"d\", 2)\n    p1, p2 = p2, p1\n    print(p1.s)\n    print(p1.n)\n    s1 = \"x\" + \"y\"\n    s2 = \"z\" + \"w\"\n    s1, s2 = s2, s1\n    print(s1)\n    print(s2)\n    es[0], es[1] = es[1], es[0]\n    match es[0]:\n        case Wide.Empty:\n            print(1)\n        case Wide.Five(a, b, c, d, e):\n            print(0)\n        case Wide.Pair(x, p):\n            print(2)\n    xs: List[Str] = [\"a\" + \"1\", \"b\" + \"2\"]\n    ys: List[Str] = [\"c\" + \"3\"]\n    xs, ys = ys, xs\n    print(len(xs))\n    print(len(ys))\n    xs[0], ys[0] = ys[0], xs[0]\n    print(xs[0])\n    print(ys[0])\n    a: Option[Str] = Some(\"a\" + \"b\")\n    b: Option[Str] = None\n    a, b = b, a\n    match a:\n        case Some(s):\n            print(s)\n        case None:\n            print(\"none-a\")\n    match b:\n        case Some(s):\n            print(s)\n        case None:\n            print(\"none-b\")\n    x: Wide = Wide.Pair(3, CP(4, True))\n    y: Wide = Wide.Empty\n    x, y = y, x\n    match y:\n        case Wide.Pair(n, p):\n            print(n + p.a)\n        case Wide.Five(a, b, c, d, e):\n            print(a)\n        case Wide.Empty:\n            print(-2)\n",
    )
    .expect("write wide aggregate fixture");
    let source = source.to_str().expect("utf-8 path");

    let llvm = run(None, &["run", source]);
    let owned = run(Some("owned"), &["run", source]);
    assert_eq!(owned.status.code(), llvm.status.code(), "exit mismatch");
    assert_eq!(stdout(&owned), stdout(&llvm), "stdout mismatch");
    assert_eq!(stderr(&owned), stderr(&llvm), "stderr mismatch");
    let expected = "8\ntrue\nfalse\n22\n1\n2\n3\n7\n5\n6\n24\n-1\n7\n2\nfalse\ncd\n2\nzw\nxy\n1\n1\n2\na1\nc3\nnone-a\nab\n7\n";
    assert_eq!(stdout(&llvm), expected);
}

#[test]
fn owned_accepts_programs_with_test_definitions_like_llvm() {
    let temp = TempDir::new("test-defs");
    let source = temp.path().join("with_tests.octo");
    fs::write(
        &source,
        "def add(a: Int, b: Int) -> Int:\n    return a + b\n\ndef main():\n    print(add(2, 5))\n\ntest \"adds\":\n    assert add(1, 2) == 3\n\ntest \"ignored by native run\":\n    x = \"a\" + \"b\"\n    assert len(x) == 2\n",
    )
    .expect("write test definitions fixture");
    let source = source.to_str().expect("utf-8 path");
    let llvm = run(None, &["run", source]);
    let owned = run(Some("owned"), &["run", source]);
    assert_eq!(owned.status.code(), llvm.status.code(), "exit mismatch");
    assert_eq!(stdout(&owned), stdout(&llvm), "stdout mismatch");
    assert_eq!(stderr(&owned), stderr(&llvm), "stderr mismatch");
    assert_eq!(stdout(&llvm), "7\n");
}

#[test]
fn owned_copy_enum_lists_match_llvm_output() {
    let temp = TempDir::new("enum-lists");
    let source = temp.path().join("enum_lists.octo");
    fs::write(
        &source,
        "enum Color:\n    Red\n    Green\n    Blue\n\nenum Point:\n    Pt(Int, Bool)\n    Empty\n\nstruct Holder:\n    opts: List[Option[Int]]\n    tag: Str\n\ndef count_some(xs: List[Option[Int]]) -> Int:\n    n: Int = 0\n    for i in 0..len(xs):\n        match xs[i]:\n            case Some(_):\n                n += 1\n            case None:\n                n += 0\n    return n\n\ndef ref_some(xs: ref List[Option[Int]]) -> Int:\n    return len(xs)\n\ndef make_opts() -> List[Option[Int]]:\n    return [Some(1), None, Some(3)]\n\ndef count_colors(xs: List[Color]) -> Int:\n    n: Int = 0\n    for i in 0..len(xs):\n        match xs[i]:\n            case Color.Red:\n                n += 1\n            case Color.Green:\n                n += 2\n            case Color.Blue:\n                n += 3\n    return n\n\ndef main():\n    xs: List[Option[Int]] = [Some(1), None, Some(3)]\n    print(len(xs))\n    print(count_some(xs.clone()))\n    print(ref_some(xs))\n    ys: List[Option[Int]] = xs.clone()\n    ys[1] = Some(9)\n    match ys[1]:\n        case Some(v):\n            print(v)\n        case None:\n            print(-1)\n    match xs[1]:\n        case Some(v):\n            print(v)\n        case None:\n            print(-1)\n    xs[0] = None\n    match xs[0]:\n        case Some(v):\n            print(v)\n        case None:\n            print(7)\n    made: List[Option[Int]] = make_opts()\n    print(len(made))\n    opts_bool: List[Option[Bool]] = [Some(True), None, Some(False)]\n    match opts_bool[0]:\n        case Some(v):\n            print(v)\n        case None:\n            print(False)\n    match opts_bool[2]:\n        case Some(v):\n            print(v)\n        case None:\n            print(True)\n    rs: List[Result[Int, Bool]] = [Ok(5), Err(True)]\n    match rs[0]:\n        case Ok(v):\n            print(v)\n        case Err(e):\n            print(0)\n    match rs[1]:\n        case Ok(v):\n            print(0)\n        case Err(e):\n            print(e)\n    cs: List[Color] = [Color.Red, Color.Green, Color.Blue, Color.Red]\n    print(count_colors(cs.clone()))\n    cs2 = cs.clone()\n    cs2[1] = Color.Blue\n    print(count_colors(cs.clone()))\n    print(count_colors(cs2.clone()))\n    ps: List[Point] = [Point.Pt(4, True), Point.Empty]\n    match ps[0]:\n        case Point.Pt(n, f):\n            print(n)\n            print(f)\n        case Point.Empty:\n            print(0)\n    ps[1] = Point.Pt(8, False)\n    match ps[1]:\n        case Point.Pt(n, f):\n            print(n)\n            print(f)\n        case Point.Empty:\n            print(0)\n    trips: List[Option[(Int, Int)]] = [Some((2, 3)), None]\n    match trips[0]:\n        case Some(pair):\n            print(pair.0 + pair.1)\n        case None:\n            print(-1)\n    trips[1] = Some((5, 6))\n    match trips[1]:\n        case Some(pair):\n            print(pair.0 * pair.1)\n        case None:\n            print(-1)\n    h = Holder([Some(6), None], \"h\")\n    match h.opts[0]:\n        case Some(v):\n            print(v)\n        case None:\n            print(-1)\n",
    )
    .expect("write copy enum list fixture");
    let source = source.to_str().expect("utf-8 path");

    let llvm = run(None, &["run", source]);
    let owned = run(Some("owned"), &["run", source]);
    assert_eq!(owned.status.code(), llvm.status.code(), "exit mismatch");
    assert_eq!(stdout(&owned), stdout(&llvm), "stdout mismatch");
    assert_eq!(stderr(&owned), stderr(&llvm), "stderr mismatch");
    let expected =
        "3\n2\n3\n9\n-1\n7\n3\ntrue\nfalse\n5\ntrue\n7\n7\n8\n4\ntrue\n8\nfalse\n5\n30\n6\n";
    assert_eq!(stdout(&llvm), expected);
}

#[test]
fn owned_affine_enum_lists_match_llvm_output() {
    let temp = TempDir::new("affine-enum-lists");
    let source = temp.path().join("affine_enum_lists.octo");
    fs::write(
        &source,
        "enum Msg:\n    Text(Str)\n    Blank\n\ndef opt_len(o: Option[Str]) -> Int:\n    match o:\n        case Some(s):\n            return len(s)\n        case None:\n            return 0\n\ndef total(xs: List[Option[Str]]) -> Int:\n    n: Int = 0\n    for i in 0..len(xs):\n        n += opt_len(xs[i].clone())\n    return n\n\ndef ref_count(xs: ref List[Option[Str]]) -> Int:\n    return len(xs)\n\ndef make() -> List[Option[Str]]:\n    a = \"hello\" + \"!\"\n    return [Some(a), None, Some(\"lit\")]\n\ndef msg_len(m: Msg) -> Int:\n    match m:\n        case Msg.Text(s):\n            return len(s)\n        case Msg.Blank:\n            return 0\n\ndef msg_total(ms: List[Msg]) -> Int:\n    n: Int = 0\n    for i in 0..len(ms):\n        n += msg_len(ms[i].clone())\n    return n\n\ndef nested_len(o: Option[List[Str]]) -> Int:\n    match o:\n        case Some(row):\n            return len(row[0]) + len(row[1])\n        case None:\n            return 0\n\ndef tuple_len(o: Option[(Str, Int)]) -> Int:\n    match o:\n        case Some(p):\n            return len(p.0) + p.1\n        case None:\n            return 0\n\ndef res_len(r: Result[Str, Int]) -> Int:\n    match r:\n        case Ok(s):\n            return len(s)\n        case Err(n):\n            return n\n\ndef optrow_len(o: Option[List[Int]]) -> Int:\n    match o:\n        case Some(row):\n            return len(row)\n        case None:\n            return 0\n\ndef row_total(rows: List[Option[List[Int]]]) -> Int:\n    n: Int = 0\n    for i in 0..len(rows):\n        n += optrow_len(rows[i].clone())\n    return n\n\nstruct Holder:\n    items: List[Option[Str]]\n    label: Str\n\ndef main():\n    a = \"ab\" + \"c\"\n    xs: List[Option[Str]] = [Some(a), None, Some(\"d\")]\n    print(len(xs))\n    print(total(xs.clone()))\n    print(ref_count(xs))\n    ys = xs.clone()\n    ys[1] = Some(\"new\" + \"!\")\n    ys[0] = None\n    print(total(xs.clone()))\n    print(total(ys.clone()))\n    print(opt_len(ys[1].clone()))\n    print(opt_len(ys[0].clone()))\n    made = make()\n    print(total(made))\n    msgs: List[Msg] = [Msg.Text(\"hi\" + \"!\"), Msg.Blank, Msg.Text(\"bye\")]\n    print(msg_total(msgs.clone()))\n    mc = msgs.clone()\n    mc[1] = Msg.Text(\"mid\" + \"dle\")\n    mc[0] = Msg.Blank\n    print(msg_total(msgs.clone()))\n    print(msg_total(mc.clone()))\n    rows: List[Option[List[Str]]] = [Some([\"a\" + \"1\", \"b\"]), None]\n    print(nested_len(rows[0].clone()))\n    rc = rows.clone()\n    rc[0] = Some([\"zz\" + \"!\", \"yy\"])\n    print(nested_len(rows[0].clone()))\n    print(nested_len(rc[0].clone()))\n    ts: List[Option[(Str, Int)]] = [Some((\"ab\" + \"c\", 4)), None]\n    print(tuple_len(ts[0].clone()))\n    tc = ts.clone()\n    tc[0] = Some((\"xyz\" + \"!\", 9))\n    tc[1] = Some((\"q\", 1))\n    print(tuple_len(ts[0].clone()))\n    print(tuple_len(tc[0].clone()))\n    print(tuple_len(tc[1].clone()))\n    rs: List[Result[Str, Int]] = [Ok(\"a\" + \"b\"), Err(7), Ok(\"xyz\")]\n    print(res_len(rs[0].clone()))\n    print(res_len(rs[1].clone()))\n    rcopy = rs.clone()\n    rcopy[1] = Ok(\"long\" + \"er\")\n    print(res_len(rs[2].clone()))\n    print(res_len(rcopy[1].clone()))\n    nested: List[Option[List[Int]]] = [Some([1, 2]), None, Some([3])]\n    print(row_total(nested.clone()))\n    nc = nested.clone()\n    nc[0] = Some([4, 5, 6])\n    nc[1] = Some([7])\n    print(row_total(nested.clone()))\n    print(row_total(nc.clone()))\n    h = Holder([Some(\"s\" + \"1\"), None], \"h\" + \"!\")\n    hc = h.clone()\n    hc.items[0] = Some(\"s2\" + \"!\")\n    print(total(h.items.clone()))\n    print(total(hc.items.clone()))\n    print(h.label)\n    print(hc.label)\n    xs[2] = None\n    print(total(xs.clone()))\n",
    )
    .expect("write affine enum list fixture");
    let source = source.to_str().expect("utf-8 path");

    let llvm = run(None, &["run", source]);
    let owned = run(Some("owned"), &["run", source]);
    assert_eq!(owned.status.code(), llvm.status.code(), "exit mismatch");
    assert_eq!(stdout(&owned), stdout(&llvm), "stdout mismatch");
    assert_eq!(stderr(&owned), stderr(&llvm), "stderr mismatch");
    let expected = "3\n4\n3\n4\n5\n4\n0\n9\n6\n6\n9\n3\n3\n5\n7\n7\n13\n2\n2\n7\n3\n6\n3\n3\n5\n2\n3\nh!\nh!\n3\n";
    assert_eq!(stdout(&llvm), expected);
}

#[test]
fn owned_nested_lists_match_llvm_output() {
    let temp = TempDir::new("nested-lists");
    let source = temp.path().join("nested_lists.octo");
    fs::write(
        &source,
        "def tag() -> List[List[Str]]:\n    a = \"a\" + \"1\"\n    return [[a, \"b\"], [], [\"c\" + \"d\"]]\n\ndef sum(xs: ref List[List[Int]]) -> Int:\n    total = 0\n    for i in 0..len(xs):\n        row = xs[i].clone()\n        for j in 0..len(row):\n            total += row[j]\n    return total\n\nstruct Holder:\n    rows: List[List[Int]]\n    label: Str\n\ndef main():\n    xs: List[List[Int]] = [[1, 2], [3], []]\n    print(len(xs))\n    print(xs[0][1])\n    print(sum(xs))\n    row = xs[0].clone()\n    row[0] = 99\n    print(xs[0][0])\n    print(row[0])\n    ys = xs.clone()\n    ys[1][0] = 7\n    print(xs[1][0])\n    print(ys[1][0])\n    xs[0] = [4, 5, 6]\n    xs[1][0] = 8\n    print(xs[0][2])\n    print(xs[1][0])\n    words = tag()\n    copy = words.clone()\n    copy[0][1] = \"changed\" + \"!\"\n    print(words[0][1])\n    print(copy[0][1])\n    print(len(words))\n    print(len(words[2]))\n    flags: List[List[Bool]] = [[True, False], [False]]\n    flags[1][0] = True\n    print(flags[0][1])\n    print(flags[1][0])\n    h = Holder([[1]], \"h\")\n    h.rows = [[7, 8], [9]]\n    print(h.rows[0][1])\n    hc = h.clone()\n    hc.rows[1][0] = 30\n    print(h.rows[1][0])\n    print(hc.rows[1][0])\n    nested: List[List[List[Int]]] = [[[1, 2]], [[3], []]]\n    print(nested[0][0][1])\n    nc = nested.clone()\n    nc[0][0][0] = 11\n    print(nested[0][0][0])\n    print(nc[0][0][0])\n    opt: Option[List[List[Int]]] = Some([[5, 6]])\n    match opt:\n        case Some(grid):\n            print(grid[0][1])\n        case None:\n            print(-1)\n    last: List[List[Int]] = [[10, 20], [30]]\n    print(sum(last))\n",
    )
    .expect("write nested list fixture");
    let source = source.to_str().expect("utf-8 path");

    let llvm = run(None, &["run", source]);
    let owned = run(Some("owned"), &["run", source]);
    assert_eq!(owned.status.code(), llvm.status.code(), "exit mismatch");
    assert_eq!(stdout(&owned), stdout(&llvm), "stdout mismatch");
    assert_eq!(stderr(&owned), stderr(&llvm), "stderr mismatch");
    let expected =
        "3\n2\n6\n1\n99\n3\n7\n6\n8\nb\nchanged!\n3\n1\nfalse\ntrue\n8\n9\n30\n2\n1\n11\n6\n60\n";
    assert_eq!(stdout(&llvm), expected);

    let trap = temp.path().join("nested_trap.octo");
    fs::write(
        &trap,
        "def main():\n    xs: List[List[Int]] = [[1], []]\n    print(xs[1][0])\n",
    )
    .expect("write nested trap fixture");
    let trap = trap.to_str().expect("utf-8 path");
    let llvm_trap = run(None, &["run", trap]);
    let owned_trap = run(Some("owned"), &["run", trap]);
    assert_eq!(
        owned_trap.status.code(),
        llvm_trap.status.code(),
        "trap exit mismatch"
    );
    assert_eq!(
        stdout(&owned_trap),
        stdout(&llvm_trap),
        "trap stdout mismatch"
    );
    assert_eq!(
        stderr(&owned_trap),
        stderr(&llvm_trap),
        "trap stderr mismatch"
    );
}

#[test]
fn owned_reports_unsupported_constructs_and_flags_without_fallback() {
    let temp = TempDir::new("reject");
    let source = temp.path().join("unsupported.octo");
    fs::write(
        &source,
        "export \"Rust\" def heavy(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int) -> Int:\n    return a\n\ndef main():\n    print(1)\n",
    )
    .expect("write unsupported fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let output = temp.path().join("unsupported");
    let output_str = output.to_str().expect("utf-8 path");
    let rejected = octo(Some("owned"))
        .args(["build", source_str, "-o", output_str])
        .output()
        .expect("octo build starts");
    assert_eq!(rejected.status.code(), Some(1));
    assert_eq!(stdout(&rejected), "");
    let err = stderr(&rejected);
    assert!(err.starts_with("error: owned backend: "), "stderr: {err}");
    assert!(
        err.contains("unsupported: export-signature"),
        "stderr: {err}"
    );
    assert!(
        !output.exists(),
        "no artifact may be written without fallback"
    );

    let invalid = run(Some("gpu"), &["run", "tests/run/hello/input.octo"]);
    assert_eq!(invalid.status.code(), Some(2));
    assert!(stderr(&invalid).contains("invalid OCTO_BACKEND value `gpu`"));

    let rejected = octo(Some("owned"))
        .args([
            "build",
            "--library",
            "--target",
            "wasm32-unknown-unknown",
            "tests/run/hello/input.octo",
        ])
        .output()
        .expect("octo starts");
    assert_eq!(rejected.status.code(), Some(2));
    let err = stderr(&rejected);
    assert!(
        err.contains("OCTO_BACKEND=owned (S3 x86-64 slice) does not support"),
        "stderr: {err}"
    );
    assert!(err.contains("wasm32 targets"), "stderr: {err}");
}

#[test]
fn owned_accepts_native_profiles_across_build_run_library_crate_and_link() {
    let temp = TempDir::new("profiles");
    let source = temp.path().join("profiles.octo");
    fs::write(
        &source,
        "struct Pair:\n    a: Int\n    b: Int\n\nexport \"C\" def profile_add(a: Int, b: Int) -> Int:\n    return a + b\n\nexport \"Rust\" def profile_rust_add(a: Int, b: Int) -> Int:\n    return a + b\n\ndef main():\n    p = Pair(20, 22)\n    print(p.a + p.b)\n",
    )
    .expect("write profile fixture");
    let source_str = source.to_str().expect("utf-8 path");

    for (opt, cpu) in [("2", "generic"), ("0", "x86-64-v2")] {
        let llvm_run = octo(None)
            .args(["run", "--opt", opt, "--cpu", cpu, source_str])
            .output()
            .expect("llvm run starts");
        let owned_run = octo(Some("owned"))
            .args(["run", "--opt", opt, "--cpu", cpu, source_str])
            .output()
            .expect("owned run starts");
        assert_eq!(
            owned_run.status.code(),
            Some(0),
            "owned --opt {opt} --cpu {cpu}: {}",
            stderr(&owned_run)
        );
        assert_eq!(
            stdout(&owned_run),
            stdout(&llvm_run),
            "stdout mismatch for --opt {opt} --cpu {cpu}"
        );
        assert_eq!(
            stderr(&owned_run),
            stderr(&llvm_run),
            "stderr mismatch for --opt {opt} --cpu {cpu}"
        );

        let exe = temp.path().join(format!("out-{opt}-{cpu}"));
        let build = octo(Some("owned"))
            .args([
                "build",
                "--opt",
                opt,
                "--cpu",
                cpu,
                source_str,
                "-o",
                exe.to_str().unwrap(),
            ])
            .output()
            .expect("owned build starts");
        assert!(
            build.status.success(),
            "owned build --opt {opt} --cpu {cpu}: {}",
            stderr(&build)
        );
        let built = Command::new(&exe).output().expect("built exe runs");
        assert_eq!(built.status.code(), Some(0));
        assert_eq!(stdout(&built), "42\n");
    }

    let archive = temp.path().join("libprofiles.a");
    let library = octo(Some("owned"))
        .args([
            "build",
            "--opt",
            "2",
            "--cpu",
            "x86-64-v2",
            source_str,
            "--library",
            "-o",
            archive.to_str().unwrap(),
        ])
        .output()
        .expect("owned library build starts");
    assert!(
        library.status.success(),
        "owned library profile build: {}",
        stderr(&library)
    );
    assert!(archive.is_file());

    let crate_dir = temp.path().join("crate");
    let crate_build = octo(Some("owned"))
        .args([
            "build",
            "--opt",
            "2",
            "--cpu",
            "x86-64-v2",
            "--rust-crate",
            crate_dir.to_str().unwrap(),
            source_str,
        ])
        .output()
        .expect("owned rust crate build starts");
    assert!(
        crate_build.status.success(),
        "owned rust crate profile build: {}",
        stderr(&crate_build)
    );
    assert!(crate_dir.join("lib").is_dir());

    let bridge_source = repo_root().join("examples/rust_bridge/src/lib.rs");
    let bridge = temp.path().join("libocto_profile_bridge.so");
    compile_bridge_cdylib(&bridge_source, &bridge);
    let linked_source = temp.path().join("linked.octo");
    fs::write(
        &linked_source,
        "extern \"C\":\n    def rs_add(a: Int, b: Int) -> Int\n\ndef main():\n    print(rs_add(20, 22))\n",
    )
    .expect("write linked fixture");
    let linked_run = octo(Some("owned"))
        .args([
            "run",
            "--opt",
            "2",
            "--cpu",
            "x86-64-v2",
            linked_source.to_str().unwrap(),
            "--link",
            bridge.to_str().unwrap(),
        ])
        .output()
        .expect("owned linked run starts");
    assert_eq!(
        linked_run.status.code(),
        Some(0),
        "owned linked profile run: {}",
        stderr(&linked_run)
    );
    assert_eq!(stdout(&linked_run), "42\n");

    let linked_exe = temp.path().join("linked-profile");
    let linked_build = octo(Some("owned"))
        .args([
            "build",
            "--opt",
            "2",
            "--cpu",
            "x86-64-v2",
            linked_source.to_str().unwrap(),
            "--link",
            bridge.to_str().unwrap(),
            "-o",
            linked_exe.to_str().unwrap(),
        ])
        .output()
        .expect("owned linked build starts");
    assert!(
        linked_build.status.success(),
        "owned linked profile build: {}",
        stderr(&linked_build)
    );
    let linked_ran = Command::new(&linked_exe).output().expect("linked exe runs");
    assert_eq!(linked_ran.status.code(), Some(0));
    assert_eq!(stdout(&linked_ran), "42\n");
}

#[test]
fn owned_profile_cache_entries_are_isolated_and_reused() {
    let temp = TempDir::new("profile-cache");
    let cache = temp.path().join("cache");
    let log = temp.path().join("clang.log");
    let wrapper = write_clang_wrapper(temp.path());
    let out = temp.path().join("out");
    let out_str = out.to_str().expect("utf-8 path");

    let build = |output: &str, opt: &str, cpu: &str| {
        let result = Command::new(env!("CARGO_BIN_EXE_octo"))
            .current_dir(repo_root())
            .env_remove("OCTO_RUNTIME")
            .env_remove("OCTO_CACHE")
            .env("OCTO_CACHE_DIR", &cache)
            .env("OCTO_CLANG", &wrapper)
            .env("OCTO_CLANG_LOG", &log)
            .env("OCTO_BACKEND", "owned")
            .args([
                "build",
                "--opt",
                opt,
                "--cpu",
                cpu,
                "tests/run/hello/input.octo",
                "-o",
                output,
            ])
            .output()
            .expect("octo build starts");
        assert!(
            result.status.success(),
            "owned profile build --opt {opt} --cpu {cpu}: {}",
            stderr(&result)
        );
    };
    let compile_count = || {
        fs::read_to_string(&log)
            .expect("read clang log")
            .lines()
            .filter(|line| !line.contains("--version"))
            .count()
    };

    build(out_str, "0", "generic");
    assert_eq!(compile_count(), 1);
    build(out_str, "2", "generic");
    assert_eq!(compile_count(), 2, "different --opt must miss the cache");
    let log_text = fs::read_to_string(&log).expect("read clang log");
    assert!(
        log_text.lines().any(|line| line.contains("-O2")),
        "profile flags must reach clang: {log_text}"
    );
    build(out_str, "2", "x86-64-v2");
    assert_eq!(compile_count(), 3, "different --cpu must miss the cache");
    build(out_str, "2", "x86-64-v2");
    assert_eq!(
        compile_count(),
        3,
        "identical profile must reuse the cache entry"
    );
    let entries: Vec<String> = fs::read_dir(&cache)
        .expect("cache dir exists")
        .map(|entry| {
            entry
                .expect("cache entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let exe_entries = entries
        .iter()
        .filter(|name| name.starts_with("exe-"))
        .count();
    assert_eq!(exe_entries, 3, "cache entries: {entries:?}");
}

#[test]
fn owned_library_exports_scalar_and_string_c_abi() {
    let temp = TempDir::new("library");
    let source = temp.path().join("owned_lib.octo");
    fs::write(
        &source,
        "def helper(x: Int) -> Int:\n    return x + 1\n\nexport \"C\" def owned_add(a: Int, b: Int) -> Int:\n    return helper(a) + b\n\nexport \"C\" def owned_not(flag: Bool) -> Bool:\n    return not flag\n\nexport \"C\" def owned_greet(name: Str) -> Str:\n    return \"hi \" + name\n\nexport \"C\" def owned_lit() -> Str:\n    return \"lit\"\n\nexport \"C\" def owned_echo(name: Str) -> Str:\n    return name\n\nexport \"C\" def owned_len_pair(a: Str, n: Int) -> Int:\n    return len(a) + n\n\nexport \"C\" def owned_void(x: Int):\n    return\n",
    )
    .expect("write library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let archive = temp.path().join("libownedlib.a");
    let archive_str = archive.to_str().expect("utf-8 path");
    let build = octo(Some("owned"))
        .args(["build", source_str, "--library", "-o", archive_str])
        .output()
        .expect("octo build starts");
    assert!(
        build.status.success(),
        "owned library build failed: {}",
        stderr(&build)
    );
    assert_eq!(stdout(&build), "");
    assert_eq!(stderr(&build), "");
    assert!(archive.is_file(), "owned library archive missing");
    let list = Command::new("ar")
        .arg("t")
        .arg(&archive)
        .output()
        .expect("ar t starts");
    assert!(list.status.success(), "ar t failed: {}", stderr(&list));
    assert_eq!(stdout(&list), "octo.o\n");

    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );

    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        "#[repr(C)]\n#[derive(Clone, Copy)]\nstruct OctoStr { ptr: *const u8, len: usize }\n\nunsafe extern \"C\" {\n    fn owned_add(a: i64, b: i64) -> i64;\n    fn owned_not(flag: bool) -> bool;\n    fn owned_greet(name: OctoStr) -> OctoStr;\n    fn owned_lit() -> OctoStr;\n    fn owned_echo(name: OctoStr) -> OctoStr;\n    fn owned_len_pair(a: OctoStr, n: i64) -> i64;\n    fn owned_void(x: i64);\n    fn octo_free(ptr: *mut u8);\n    fn octo_runtime_finish();\n}\n\nfn s(text: &str) -> OctoStr { OctoStr { ptr: text.as_ptr(), len: text.len() } }\nfn take(value: OctoStr) -> String {\n    let bytes = if value.len == 0 { Vec::new() } else { unsafe { std::slice::from_raw_parts(value.ptr, value.len) }.to_vec() };\n    unsafe { octo_free(value.ptr as *mut u8) };\n    String::from_utf8(bytes).unwrap()\n}\n\nfn main() {\n    unsafe {\n        println!(\"{}\", owned_add(2, 3));\n        println!(\"{}\", owned_not(false));\n        println!(\"{}\", take(owned_greet(s(\"bob\"))));\n        println!(\"{}\", take(owned_lit()));\n        println!(\"{}\", take(owned_echo(s(\"borrowed\"))));\n        println!(\"{}\", owned_len_pair(s(\"abc\"), 4));\n        owned_void(9);\n        octo_runtime_finish();\n    }\n}\n",
    )
    .expect("write host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let host_exe = temp.path().join("host");
    let compile = Command::new(&rustc)
        .args(["--edition=2024", "-C", "opt-level=2"])
        .arg(&host_source)
        .arg("-L")
        .arg(format!("native={}", temp.path().display()))
        .args([
            "-l",
            "static=ownedlib",
            "-l",
            "static=octo_runtime_host",
            "-o",
        ])
        .arg(&host_exe)
        .output()
        .expect("rustc starts");
    assert!(
        compile.status.success(),
        "host compile failed: {}",
        stderr(&compile)
    );
    let ran = Command::new(&host_exe).output().expect("host runs");
    assert_eq!(ran.status.code(), Some(0), "stderr: {}", stderr(&ran));
    let expected = "6\ntrue\nhi bob\nlit\nborrowed\n7\n";
    assert_eq!(stdout(&ran), expected);
    assert_eq!(stderr(&ran), "");

    let llvm_archive = temp.path().join("libownedlibllvm.a");
    let llvm_build = octo(None)
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            llvm_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        llvm_build.status.success(),
        "llvm library build failed: {}",
        stderr(&llvm_build)
    );
    let llvm_host = temp.path().join("host-llvm");
    let compile = Command::new(&rustc)
        .args(["--edition=2024", "-C", "opt-level=2"])
        .arg(&host_source)
        .arg("-L")
        .arg(format!("native={}", temp.path().display()))
        .args([
            "-l",
            "static=ownedlibllvm",
            "-l",
            "static=octo_runtime_host",
            "-o",
        ])
        .arg(&llvm_host)
        .output()
        .expect("rustc starts");
    assert!(
        compile.status.success(),
        "llvm host compile failed: {}",
        stderr(&compile)
    );
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stdout(&llvm_ran), expected);
    assert_eq!(stderr(&llvm_ran), "");

    let bad = temp.path().join("bad.octo");
    fs::write(
        &bad,
        "export \"Rust\" def total(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int) -> Int:\n    return a\n",
    )
    .expect("write bad export fixture");
    let bad_archive = temp.path().join("bad.a");
    let rejected = octo(Some("owned"))
        .args([
            "build",
            bad.to_str().unwrap(),
            "--library",
            "-o",
            bad_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert_eq!(rejected.status.code(), Some(1));
    assert_eq!(stdout(&rejected), "");
    let err = stderr(&rejected);
    assert!(err.starts_with("error: owned backend: "), "stderr: {err}");
    assert!(
        err.contains("unsupported: export-signature"),
        "stderr: {err}"
    );
    assert!(
        !bad_archive.exists(),
        "rejected library must not be written"
    );

    let rust = temp.path().join("rust.octo");
    fs::write(
        &rust,
        "export \"Rust\" def rust_add(a: Int) -> Int:\n    return a + 1\n",
    )
    .expect("write rust export fixture");
    let rust_archive = temp.path().join("rust.a");
    let built = octo(Some("owned"))
        .args([
            "build",
            rust.to_str().unwrap(),
            "--library",
            "-o",
            rust_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert_eq!(built.status.code(), Some(0), "stderr: {}", stderr(&built));
    assert_eq!(stdout(&built), "");
    assert!(rust_archive.is_file(), "owned rust export archive missing");
    let symbols = Command::new("nm")
        .args(["-g", "--defined-only"])
        .arg(&rust_archive)
        .output()
        .expect("nm starts");
    assert!(symbols.status.success());
    let symbols = String::from_utf8_lossy(&symbols.stdout);
    assert!(
        symbols.lines().any(|line| line.ends_with(" T rust_add")),
        "global rust export symbol missing:\n{symbols}"
    );
}

#[test]
fn owned_library_exports_lists_and_scalar_options_results() {
    let temp = TempDir::new("library-lists");
    let source = temp.path().join("owned_lists.octo");
    fs::write(
        &source,
        "export \"C\" def owned_sum(xs: List[Int]) -> Int:\n    total = 0\n    for x in xs:\n        total = total + x\n    return total\n\nexport \"C\" def owned_twice(xs: List[Int]) -> List[Int]:\n    return [xs[0] * 2, xs[1] * 2]\n\nexport \"C\" def owned_count_true(flags: List[Bool]) -> Int:\n    total = 0\n    for flag in flags:\n        if flag:\n            total = total + 1\n    return total\n\nexport \"C\" def owned_invert(flags: List[Bool]) -> List[Bool]:\n    return [not flags[0], not flags[1]]\n\nexport \"C\" def owned_opt_inc(x: Option[Int]) -> Option[Int]:\n    match x:\n        case Some(v):\n            return Some(v + 1)\n        case None:\n            return None\n\nexport \"C\" def owned_opt_not(x: Option[Bool]) -> Option[Bool]:\n    match x:\n        case Some(v):\n            return Some(not v)\n        case None:\n            return None\n\nexport \"C\" def owned_res_inc(x: Result[Int, Int]) -> Result[Int, Int]:\n    match x:\n        case Ok(v):\n            return Ok(v + 1)\n        case Err(e):\n            return Err(e)\n\nexport \"C\" def owned_res_not(x: Result[Bool, Bool]) -> Result[Bool, Bool]:\n    match x:\n        case Ok(v):\n            return Ok(not v)\n        case Err(e):\n            return Err(not e)\n\nexport \"C\" def owned_res_mixed(x: Result[Int, Bool]) -> Result[Int, Bool]:\n    match x:\n        case Ok(v):\n            return Ok(v + 1)\n        case Err(e):\n            return Err(not e)\n",
    )
    .expect("write library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libownedlistsowned.a");
    let llvm_archive = temp.path().join("libownedlistsllvm.a");

    let build_owned = octo(Some("owned"))
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            owned_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_owned.status.success(),
        "owned library build failed: {}",
        stderr(&build_owned)
    );
    let build_llvm = octo(None)
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            llvm_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_llvm.status.success(),
        "llvm library build failed: {}",
        stderr(&build_llvm)
    );

    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );

    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        "#[repr(C)]\n#[derive(Clone, Copy)]\nstruct OctoIntList { ptr: *mut i64, len: i64 }\n\n#[repr(C)]\n#[derive(Clone, Copy)]\nstruct OctoBoolList { ptr: *mut u8, len: i64 }\n\n#[repr(C)]\n#[derive(Clone, Copy)]\nstruct OctoOption { tag: i64, payload: i64 }\n\n#[repr(C)]\n#[derive(Clone, Copy)]\nstruct OctoResult { tag: i64, payload: i64 }\n\nunsafe extern \"C\" {\n    fn owned_sum(xs: OctoIntList) -> i64;\n    fn owned_twice(xs: OctoIntList) -> OctoIntList;\n    fn owned_count_true(flags: OctoBoolList) -> i64;\n    fn owned_invert(flags: OctoBoolList) -> OctoBoolList;\n    fn owned_opt_inc(x: OctoOption) -> OctoOption;\n    fn owned_opt_not(x: OctoOption) -> OctoOption;\n    fn owned_res_inc(x: OctoResult) -> OctoResult;\n    fn owned_res_not(x: OctoResult) -> OctoResult;\n    fn owned_res_mixed(x: OctoResult) -> OctoResult;\n    fn octo_alloc(size: i64) -> *mut u8;\n    fn octo_free(ptr: *mut u8);\n    fn octo_runtime_finish();\n}\n\nfn alloc_ints(values: &[i64]) -> OctoIntList {\n    let ptr = unsafe { octo_alloc((values.len() * 8) as i64) } as *mut i64;\n    if !values.is_empty() {\n        unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), ptr, values.len()) };\n    }\n    OctoIntList { ptr, len: values.len() as i64 }\n}\n\nfn take_ints(list: OctoIntList) -> Vec<i64> {\n    let values = if list.len == 0 {\n        Vec::new()\n    } else {\n        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()\n    };\n    unsafe { octo_free(list.ptr as *mut u8) };\n    values\n}\n\nfn alloc_bools(values: &[u8]) -> OctoBoolList {\n    let ptr = unsafe { octo_alloc(values.len() as i64) };\n    if !values.is_empty() {\n        unsafe { std::ptr::copy_nonoverlapping(values.as_ptr(), ptr, values.len()) };\n    }\n    OctoBoolList { ptr, len: values.len() as i64 }\n}\n\nfn take_bools(list: OctoBoolList) -> Vec<u8> {\n    let values = if list.len == 0 {\n        Vec::new()\n    } else {\n        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()\n    };\n    unsafe { octo_free(list.ptr as *mut u8) };\n    values\n}\n\nfn opt(value: OctoOption) -> String { format!(\"opt({},{})\", value.tag, value.payload) }\nfn res(value: OctoResult) -> String { format!(\"res({},{})\", value.tag, value.payload) }\n\nfn main() {\n    unsafe {\n        println!(\"{}\", owned_sum(alloc_ints(&[20, 22])));\n        println!(\"{:?}\", take_ints(owned_twice(alloc_ints(&[20, 21]))));\n        println!(\"{}\", owned_count_true(alloc_bools(&[1, 0, 1])));\n        println!(\"{:?}\", take_bools(owned_invert(alloc_bools(&[1, 0]))));\n        println!(\"{}\", owned_count_true(alloc_bools(&[])));\n        println!(\"{:?}\", take_ints(owned_twice(alloc_ints(&[0, 7]))));\n        println!(\"{}\", opt(owned_opt_inc(OctoOption { tag: 0, payload: 41 })));\n        println!(\"{}\", opt(owned_opt_inc(OctoOption { tag: 1, payload: 0 })));\n        println!(\"{}\", opt(owned_opt_inc(OctoOption { tag: 2, payload: 99 })));\n        println!(\"{}\", opt(owned_opt_not(OctoOption { tag: 0, payload: 1 })));\n        println!(\"{}\", opt(owned_opt_not(OctoOption { tag: 0, payload: 0 })));\n        println!(\"{}\", opt(owned_opt_not(OctoOption { tag: 0, payload: 2 })));\n        println!(\"{}\", opt(owned_opt_not(OctoOption { tag: 1, payload: 0 })));\n        println!(\"{}\", res(owned_res_inc(OctoResult { tag: 0, payload: 41 })));\n        println!(\"{}\", res(owned_res_inc(OctoResult { tag: 1, payload: 9 })));\n        println!(\"{}\", res(owned_res_inc(OctoResult { tag: 7, payload: 9 })));\n        println!(\"{}\", res(owned_res_not(OctoResult { tag: 0, payload: 1 })));\n        println!(\"{}\", res(owned_res_not(OctoResult { tag: 1, payload: 0 })));\n        println!(\"{}\", res(owned_res_not(OctoResult { tag: 1, payload: 2 })));\n        println!(\"{}\", res(owned_res_mixed(OctoResult { tag: 0, payload: 5 })));\n        println!(\"{}\", res(owned_res_mixed(OctoResult { tag: 1, payload: 1 })));\n        println!(\"{}\", res(owned_res_mixed(OctoResult { tag: 1, payload: 0 })));\n        println!(\"{}\", res(owned_res_mixed(OctoResult { tag: 1, payload: 2 })));\n        octo_runtime_finish();\n    }\n}\n",
    )
    .expect("write host fixture");

    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };

    let owned_host = compile_host("static=ownedlistsowned", "host-owned");
    let llvm_host = compile_host("static=ownedlistsllvm", "host-llvm");

    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");

    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "42\n[40, 42]\n2\n[0, 1]\n0\n[0, 14]\nopt(0,42)\nopt(1,0)\nopt(1,0)\nopt(0,0)\nopt(0,1)\nopt(0,0)\nopt(1,0)\nres(0,42)\nres(1,9)\nres(1,9)\nres(0,0)\nres(1,1)\nres(1,0)\nres(0,6)\nres(1,0)\nres(1,1)\nres(1,0)\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_library_archive_cache_is_isolated_and_reused() {
    let temp = TempDir::new("libcache");
    let cache = temp.path().join("cache");
    let log = temp.path().join("clang.log");
    let wrapper = write_clang_wrapper(temp.path());
    let source = temp.path().join("libcache.octo");
    fs::write(
        &source,
        "export \"C\" def cache_add(a: Int, b: Int) -> Int:\n    return a + b\n",
    )
    .expect("write cache fixture");
    let out = temp.path().join("libcache.a");
    let out_str = out.to_str().expect("utf-8 path");
    let build = |output: &str| {
        let result = Command::new(env!("CARGO_BIN_EXE_octo"))
            .current_dir(repo_root())
            .env_remove("OCTO_RUNTIME")
            .env_remove("OCTO_CACHE")
            .env("OCTO_CACHE_DIR", &cache)
            .env("OCTO_CLANG", &wrapper)
            .env("OCTO_CLANG_LOG", &log)
            .env("OCTO_BACKEND", "owned")
            .args(["build", source.to_str().unwrap(), "--library", "-o", output])
            .output()
            .expect("octo build starts");
        assert!(
            result.status.success(),
            "owned library build failed: {}",
            stderr(&result)
        );
    };
    build(out_str);
    let first = fs::read_to_string(&log).expect("read first clang log");
    let first_compiles = first
        .lines()
        .filter(|line| !line.contains("--version"))
        .count();
    assert_eq!(first_compiles, 1, "first build log: {first}");
    build(out_str);
    let second = fs::read_to_string(&log).expect("read second clang log");
    let second_compiles = second
        .lines()
        .filter(|line| !line.contains("--version"))
        .count();
    assert_eq!(
        second_compiles, first_compiles,
        "warm owned library build should reuse cached archive: {second}"
    );
    let entries: Vec<String> = fs::read_dir(&cache)
        .expect("cache dir exists")
        .map(|entry| {
            entry
                .expect("cache entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert!(
        entries.iter().any(|name| name.starts_with("lib-")),
        "cache entries: {entries:?}"
    );
}

#[test]
fn owned_extern_calls_and_link_match_llvm() {
    let temp = TempDir::new("extern");
    let bridge_source = repo_root().join("examples/rust_bridge/src/lib.rs");
    let bridge = temp.path().join("libocto_owned_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );

    let source = temp.path().join("extern_calls.octo");
    fs::write(
        &source,
        "extern \"C\":\n    def rs_add(a: Int, b: Int) -> Int\n    def rs_is_even(n: Int) -> Bool\n    def rs_not(flag: Bool) -> Bool\n    def rs_greet(name: Str) -> Str\n    def rs_len(text: Str) -> Int\n\ndef main():\n    print(rs_add(20, 22))\n    print(rs_is_even(42))\n    print(rs_not(False))\n    greeting = rs_greet(\"octo\")\n    print(greeting)\n    print(rs_len(greeting))\n    print(\"still owned: \" + greeting)\n    print(rs_len(\"borrowed \" + \"view\"))\n    print(rs_greet(\"direct\"))\n    print(rs_len(rs_greet(\"temp\")))\n",
    )
    .expect("write extern fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");

    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    assert_eq!(
        stdout(&llvm_run),
        "42\ntrue\ntrue\nhello, octo!\n12\nstill owned: hello, octo!\n13\nhello, direct!\n12\n"
    );

    let exe = temp.path().join("extern-owned");
    let build = octo(Some("owned"))
        .args(["build", source_str, "--link", bridge_str, "-o"])
        .arg(&exe)
        .output()
        .expect("owned build starts");
    assert!(
        build.status.success(),
        "owned linked build failed: {}",
        stderr(&build)
    );
    assert_eq!(stdout(&build), "");
    assert_eq!(stderr(&build), "");
    let ran = Command::new(&exe)
        .current_dir(temp.path())
        .output()
        .expect("built executable runs");
    assert_eq!(ran.status.code(), Some(0), "stderr: {}", stderr(&ran));
    assert_eq!(stdout(&ran), stdout(&llvm_run));
    assert_eq!(stderr(&ran), "");

    let nm = Command::new("nm")
        .args(["-D", "--defined-only"])
        .arg(&exe)
        .output()
        .expect("nm starts");
    assert!(nm.status.success(), "nm failed: {}", stderr(&nm));
    let mut exported: Vec<String> = stdout(&nm)
        .lines()
        .filter_map(|line| line.split_whitespace().last().map(str::to_string))
        .collect();
    exported.sort();
    let mut expected = vec![
        "octo_abort",
        "octo_alloc",
        "octo_free",
        "octo_print",
        "octo_print_bool",
        "octo_print_int",
        "octo_runtime_finish",
        "octo_str_clone",
        "octo_str_concat",
        "octo_str_eq",
    ];
    expected.sort();
    assert_eq!(exported, expected, "owned linked executable exports");

    let missing = temp.path().join("missing.a");
    let rejected = octo(Some("owned"))
        .args([
            "run",
            source_str,
            "--link",
            missing.to_str().expect("utf-8 path"),
        ])
        .output()
        .expect("owned run starts");
    assert_eq!(rejected.status.code(), Some(1));
    assert_eq!(stdout(&rejected), "");
    assert!(
        stderr(&rejected).contains("does not exist or is not a file"),
        "stderr: {}",
        stderr(&rejected)
    );
}

#[test]
fn owned_extern_c_lists_and_scalar_options_results_match_llvm() {
    let temp = TempDir::new("extern-lists");
    let bridge_source = repo_root().join("examples/rust_bridge/src/lib.rs");
    let bridge = temp.path().join("libocto_owned_lists_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );

    let source = temp.path().join("extern_lists.octo");
    fs::write(
        &source,
        "extern \"C\":\n    def rs_sum(xs: List[Int]) -> Int\n    def rs_double_all(xs: List[Int]) -> List[Int]\n    def rs_count_true(flags: List[Bool]) -> Int\n    def rs_invert_all(flags: List[Bool]) -> List[Bool]\n    def rs_opt_inc(x: Option[Int]) -> Option[Int]\n    def rs_opt_not(x: Option[Bool]) -> Option[Bool]\n    def rs_result_inc(x: Result[Int, Int]) -> Result[Int, Int]\n    def rs_result_not(x: Result[Bool, Bool]) -> Result[Bool, Bool]\n    def rs_result_swap(x: Result[Int, Int]) -> Result[Int, Int]\n\ndef main():\n    print(rs_sum([20, 22]))\n    print(rs_sum([]))\n    doubled = rs_double_all([5, 6])\n    print(len(doubled))\n    for x in doubled:\n        print(x)\n    print(rs_count_true([True, False, True, True]))\n    print(rs_count_true([]))\n    flags = rs_invert_all([True, False, True])\n    print(len(flags))\n    for flag in flags:\n        print(flag)\n    print(len(rs_invert_all([])))\n    inc = rs_opt_inc(Some(41))\n    match inc:\n        case Some(v):\n            print(v)\n        case None:\n            print(\"none\")\n    no_int: Option[Int] = None\n    inc_none = rs_opt_inc(no_int)\n    match inc_none:\n        case Some(v):\n            print(\"bad\")\n        case None:\n            print(\"none\")\n    not_true = rs_opt_not(Some(True))\n    match not_true:\n        case Some(v):\n            print(v)\n        case None:\n            print(\"bad\")\n    no_bool: Option[Bool] = None\n    not_none = rs_opt_not(no_bool)\n    match not_none:\n        case Some(v):\n            print(\"bad\")\n        case None:\n            print(\"none\")\n    ok_inc = rs_result_inc(Ok(41))\n    match ok_inc:\n        case Ok(v):\n            print(v)\n        case Err(e):\n            print(\"bad\")\n    err_inc = rs_result_inc(Err(7))\n    match err_inc:\n        case Ok(v):\n            print(\"bad\")\n        case Err(e):\n            print(e)\n    flip_true = rs_result_not(Ok(True))\n    match flip_true:\n        case Ok(v):\n            print(v)\n        case Err(e):\n            print(\"bad\")\n    flip_false = rs_result_not(Err(False))\n    match flip_false:\n        case Ok(v):\n            print(\"bad\")\n        case Err(e):\n            print(e)\n    swap_ok = rs_result_swap(Ok(5))\n    match swap_ok:\n        case Ok(v):\n            print(v)\n        case Err(e):\n            print(e)\n    swap_err = rs_result_swap(Err(9))\n    match swap_err:\n        case Ok(v):\n            print(v)\n        case Err(e):\n            print(e)\n",
    )
    .expect("write extern list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");

    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "42\n0\n2\n10\n12\n3\n0\n3\nfalse\ntrue\nfalse\n0\n42\nnone\nfalse\nnone\n42\n7\nfalse\ntrue\n105\n10\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_extern_c_string_lists_match_llvm() {
    let temp = TempDir::new("extern-string-lists");
    let bridge_source = repo_root().join("examples/rust_bridge/src/lib.rs");
    let bridge = temp.path().join("libocto_owned_string_lists_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );

    let source = temp.path().join("extern_string_lists.octo");
    fs::write(
        &source,
        "extern \"C\":\n    def rs_str_join(xs: List[Str]) -> Str\n    def rs_str_reverse(xs: List[Str]) -> List[Str]\n\ndef main():\n    words: List[Str] = [\"owned\" + \"\", \"list\" + \"\"]\n    print(rs_str_join(words))\n    joined = rs_str_join([\"red\", \"green\", \"blue\"])\n    print(joined)\n    print(rs_str_join([]))\n    reversed = rs_str_reverse([\"first\", \"second\"])\n    print(len(reversed))\n    for i in 0..len(reversed):\n        print(reversed[i].clone())\n    print(rs_str_join(rs_str_reverse([])))\n",
    )
    .expect("write extern string list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");

    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "owned|list\nred|green|blue\n\n2\nsecond\nfirst\n\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_string_lists() {
    let temp = TempDir::new("library-string-lists");
    let source = temp.path().join("owned_string_lists.octo");
    fs::write(
        &source,
        "export \"C\" def owned_join(xs: List[Str]) -> Str:\n    if len(xs) == 0:\n        return \"empty\"\n    return xs[0] + xs[1]\n\nexport \"C\" def owned_wrap(xs: List[Str]) -> List[Str]:\n    return [xs[0] + \"!\", xs[1] + \"?\"]\n\nexport \"C\" def owned_make() -> List[Str]:\n    return [\"a\", \"b\"]\n\nexport \"C\" def owned_copy(xs: List[Str]) -> List[Str]:\n    return xs\n",
    )
    .expect("write string list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libownedstringsowned.a");
    let llvm_archive = temp.path().join("libownedstringsllvm.a");

    let build_owned = octo(Some("owned"))
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            owned_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_owned.status.success(),
        "owned library build failed: {}",
        stderr(&build_owned)
    );
    let build_llvm = octo(None)
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            llvm_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_llvm.status.success(),
        "llvm library build failed: {}",
        stderr(&build_llvm)
    );

    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );

    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        "#[repr(C)]\n#[derive(Clone, Copy)]\nstruct OctoStr { ptr: *mut u8, len: usize }\n\n#[repr(C)]\n#[derive(Clone, Copy)]\nstruct OctoStrList { ptr: *mut OctoStr, len: i64 }\n\nunsafe extern \"C\" {\n    fn owned_join(xs: OctoStrList) -> OctoStr;\n    fn owned_wrap(xs: OctoStrList) -> OctoStrList;\n    fn owned_make() -> OctoStrList;\n    fn owned_copy(xs: OctoStrList) -> OctoStrList;\n    fn octo_alloc(size: i64) -> *mut u8;\n    fn octo_free(ptr: *mut u8);\n    fn octo_runtime_finish();\n}\n\nfn alloc_bytes(bytes: &[u8]) -> OctoStr {\n    let ptr = unsafe { octo_alloc(bytes.len() as i64) };\n    if !bytes.is_empty() {\n        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };\n    }\n    OctoStr { ptr, len: bytes.len() }\n}\n\nfn make_list(values: &[&[u8]]) -> OctoStrList {\n    let ptr = unsafe { octo_alloc((values.len() * std::mem::size_of::<OctoStr>()) as i64) } as *mut OctoStr;\n    for (index, value) in values.iter().enumerate() {\n        unsafe { ptr.add(index).write(alloc_bytes(value)) };\n    }\n    OctoStrList { ptr, len: values.len() as i64 }\n}\n\nfn take_str(value: OctoStr) -> String {\n    let bytes = if value.len == 0 {\n        Vec::new()\n    } else {\n        unsafe { std::slice::from_raw_parts(value.ptr, value.len) }.to_vec()\n    };\n    unsafe { octo_free(value.ptr) };\n    String::from_utf8(bytes).expect(\"utf-8\")\n}\n\nfn take_list(list: OctoStrList) -> Vec<String> {\n    let values = if list.len == 0 {\n        Vec::new()\n    } else {\n        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()\n    };\n    let out = values.into_iter().map(take_str).collect();\n    unsafe { octo_free(list.ptr as *mut u8) };\n    out\n}\n\nfn main() {\n    unsafe {\n        println!(\"{}\", take_str(owned_join(make_list(&[b\"hello\", b\"world\"]))));\n        println!(\"{}\", take_str(owned_join(make_list(&[]))));\n        println!(\"{}\", take_str(owned_join(make_list(&[b\"\", b\"x\"]))));\n        println!(\"{}\", take_list(owned_wrap(make_list(&[b\"a\", b\"b\"]))).join(\",\"));\n        println!(\"{}\", take_list(owned_wrap(make_list(&[b\"\", b\"\"]))).join(\",\"));\n        println!(\"{}\", take_list(owned_make()).join(\",\"));\n        println!(\"{}\", take_list(owned_copy(make_list(&[]))).join(\",\"));\n        println!(\"{}\", take_list(owned_copy(make_list(&[b\"one\", b\"two\"]))).join(\",\"));\n        octo_runtime_finish();\n    }\n}\n",
    )
    .expect("write host fixture");

    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };

    let owned_host = compile_host("static=ownedstringsowned", "host-owned");
    let llvm_host = compile_host("static=ownedstringsllvm", "host-llvm");

    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");

    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "helloworld\nempty\nx\na!,b?\n!,?\na,b\n\none,two\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_string_options_results_match_llvm() {
    let temp = TempDir::new("extern-string-options-results");
    let bridge_source = repo_root().join("examples/rust_bridge/src/lib.rs");
    let bridge = temp
        .path()
        .join("libocto_owned_string_options_results_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );

    let source = temp.path().join("extern_string_options_results.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt_str_len(x: Option[Str]) -> Int
    def rs_opt_str_wrap(x: Option[Str]) -> Option[Str]
    def rs_resstr_len(x: Result[Str, Str]) -> Int
    def rs_resstr_wrap(x: Result[Str, Str]) -> Result[Str, Str]

def main():
    some: Option[Str] = Some("hello")
    print(rs_opt_str_len(some))
    none: Option[Str] = None
    print(rs_opt_str_len(none))
    owned: Option[Str] = Some("a" + "b")
    wrapped_owned = rs_opt_str_wrap(owned)
    match wrapped_owned:
        case Some(v):
            print(v)
        case None:
            print("none")
    lit: Option[Str] = Some("lit")
    wrapped_lit = rs_opt_str_wrap(lit)
    match wrapped_lit:
        case Some(v):
            print(v)
        case None:
            print("none")
    empty: Option[Str] = Some("")
    wrapped_empty = rs_opt_str_wrap(empty)
    match wrapped_empty:
        case Some(v):
            print(v)
        case None:
            print("none")
    no_wrap: Option[Str] = None
    wrapped_none = rs_opt_str_wrap(no_wrap)
    match wrapped_none:
        case Some(v):
            print("bad")
        case None:
            print("none")
    ok_text: Result[Str, Str] = Ok("hello")
    print(rs_resstr_len(ok_text))
    err_text: Result[Str, Str] = Err("bad")
    print(rs_resstr_len(err_text))
    lit_ok: Result[Str, Str] = Ok("lit")
    wrapped_ok = rs_resstr_wrap(lit_ok)
    match wrapped_ok:
        case Ok(v):
            print(v)
        case Err(v):
            print("bad")
    lit_err: Result[Str, Str] = Err("oops")
    wrapped_err = rs_resstr_wrap(lit_err)
    match wrapped_err:
        case Ok(v):
            print("bad")
        case Err(v):
            print(v)
    owned_word = "a" + "b"
    owned_res: Result[Str, Str] = Ok(owned_word)
    wrapped_owned_ok = rs_resstr_wrap(owned_res)
    match wrapped_owned_ok:
        case Ok(v):
            print(v)
        case Err(v):
            print("bad")
    owned_err_word = "x" + "y"
    owned_err: Result[Str, Str] = Err(owned_err_word)
    wrapped_owned_err = rs_resstr_wrap(owned_err)
    match wrapped_owned_err:
        case Ok(v):
            print("bad")
        case Err(v):
            print(v)
"#,
    )
    .expect("write extern string option/result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");

    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "5\n-1\n[ab]\n[lit]\n[]\nnone\n5\n3\n[lit]\n!oops!\n[ab]\n!xy!\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_string_options_results() {
    let temp = TempDir::new("library-string-options-results");
    let source = temp.path().join("owned_string_options_results.octo");
    fs::write(
        &source,
        r#"export "C" def owned_opt_len(x: Option[Str]) -> Int:
    match x:
        case Some(s):
            return len(s)
        case None:
            return -1

export "C" def owned_opt_wrap(x: Option[Str]) -> Option[Str]:
    match x:
        case Some(s):
            return Some("[" + s + "]")
        case None:
            return None

export "C" def owned_opt_lit() -> Option[Str]:
    return Some("literal")

export "C" def owned_res_len(x: Result[Str, Str]) -> Int:
    match x:
        case Ok(s):
            return len(s)
        case Err(e):
            return len(e)

export "C" def owned_res_wrap(x: Result[Str, Str]) -> Result[Str, Str]:
    match x:
        case Ok(s):
            return Ok("<" + s + ">")
        case Err(e):
            return Err("[" + e + "]")
"#,
    )
    .expect("write string option/result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libownedstrresowned.a");
    let llvm_archive = temp.path().join("libownedstrresllvm.a");

    let build_owned = octo(Some("owned"))
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            owned_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_owned.status.success(),
        "owned library build failed: {}",
        stderr(&build_owned)
    );
    let build_llvm = octo(None)
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            llvm_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_llvm.status.success(),
        "llvm library build failed: {}",
        stderr(&build_llvm)
    );

    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );

    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct OctoStr { ptr: *mut u8, len: usize }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoOptionStr { tag: i64, value: OctoStr }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoResultStr { tag: i64, value: OctoStr }

unsafe extern "C" {
    fn owned_opt_len(x: OctoOptionStr) -> i64;
    fn owned_opt_wrap(x: OctoOptionStr) -> OctoOptionStr;
    fn owned_opt_lit() -> OctoOptionStr;
    fn owned_res_len(x: OctoResultStr) -> i64;
    fn owned_res_wrap(x: OctoResultStr) -> OctoResultStr;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}

fn alloc_bytes(bytes: &[u8]) -> OctoStr {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) }
    }
    OctoStr { ptr, len: bytes.len() }
}

fn opt_some(bytes: &[u8]) -> OctoOptionStr {
    OctoOptionStr { tag: 0, value: alloc_bytes(bytes) }
}

fn opt_none() -> OctoOptionStr {
    OctoOptionStr { tag: 1, value: OctoStr { ptr: std::ptr::null_mut(), len: 0 } }
}

fn res(tag: i64, bytes: &[u8]) -> OctoResultStr {
    OctoResultStr { tag, value: alloc_bytes(bytes) }
}

fn take_str(value: OctoStr) -> String {
    let bytes = if value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(value.ptr, value.len) }.to_vec()
    };
    unsafe { octo_free(value.ptr) };
    String::from_utf8(bytes).expect("utf-8")
}

fn show_opt(value: OctoOptionStr) -> String {
    if value.tag == 0 {
        format!("some({})", take_str(value.value))
    } else {
        "none".to_string()
    }
}

fn show_res(value: OctoResultStr) -> String {
    if value.tag == 0 {
        format!("ok({})", take_str(value.value))
    } else {
        format!("err({})", take_str(value.value))
    }
}

fn main() {
    unsafe {
        println!("{}", owned_opt_len(opt_some(b"hello")));
        println!("{}", owned_opt_len(opt_none()));
        println!("{}", show_opt(owned_opt_wrap(opt_some(b"world"))));
        println!("{}", show_opt(owned_opt_wrap(opt_some(b""))));
        println!("{}", show_opt(owned_opt_wrap(opt_none())));
        println!("{}", show_opt(owned_opt_lit()));
        println!("{}", owned_res_len(res(0, b"hello")));
        println!("{}", owned_res_len(res(1, b"bad")));
        println!("{}", show_res(owned_res_wrap(res(0, b"ok"))));
        println!("{}", show_res(owned_res_wrap(res(1, b"err"))));
        println!("{}", show_res(owned_res_wrap(res(1, b""))));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write host fixture");

    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };

    let owned_host = compile_host("static=ownedstrresowned", "host-owned");
    let llvm_host = compile_host("static=ownedstrresllvm", "host-llvm");

    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");

    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "5\n-1\nsome([world])\nsome([])\nnone\nsome(literal)\n5\n3\nok(<ok>)\nerr([err])\nerr([])\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_list_options_match_llvm() {
    let temp = TempDir::new("extern-list-options");
    let bridge_source = repo_root().join("examples/rust_bridge/src/lib.rs");
    let bridge = temp.path().join("libocto_owned_list_options_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );

    let source = temp.path().join("extern_list_options.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt_list_sum(x: Option[List[Int]]) -> Int
    def rs_opt_list_double(x: Option[List[Int]]) -> Option[List[Int]]

def main():
    some_list: Option[List[Int]] = Some([1, 2, 3])
    print(rs_opt_list_sum(some_list))
    none_list: Option[List[Int]] = None
    print(rs_opt_list_sum(none_list))
    doubled = rs_opt_list_double(Some([4, 5]))
    match doubled:
        case Some(vs):
            print(len(vs))
            for value in vs:
                print(value)
        case None:
            print("none")
    empty_list: Option[List[Int]] = Some([])
    empty_doubled = rs_opt_list_double(empty_list)
    match empty_doubled:
        case Some(vs):
            print(len(vs))
        case None:
            print("none")
    no_doubled = rs_opt_list_double(None)
    match no_doubled:
        case Some(vs):
            print("bad")
        case None:
            print("none")
"#,
    )
    .expect("write extern list option fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");

    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "6\n-1\n2\n8\n10\n0\nnone\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_list_options() {
    let temp = TempDir::new("library-list-options");
    let source = temp.path().join("owned_list_options.octo");
    fs::write(
        &source,
        r#"export "C" def owned_opt_list_len(x: Option[List[Int]]) -> Int:
    match x:
        case Some(xs):
            return len(xs)
        case None:
            return -1

export "C" def owned_opt_list_echo(x: Option[List[Int]]) -> Option[List[Int]]:
    return x

export "C" def owned_opt_list_make() -> Option[List[Int]]:
    values: List[Int] = [1, 2]
    return Some(values)

export "C" def owned_opt_str_list_join(x: Option[List[Str]]) -> Str:
    match x:
        case Some(xs):
            out = ""
            for i in 0..len(xs):
                if i > 0:
                    out += "|"
                out += xs[i].clone()
            return out
        case None:
            return "none"

export "C" def owned_opt_strs_echo(x: Option[List[Str]]) -> Option[List[Str]]:
    return x

export "C" def owned_opt_strs_make() -> Option[List[Str]]:
    values: List[Str] = ["x", "yy"]
    return Some(values)

export "C" def owned_opt_bool_len(x: Option[List[Bool]]) -> Int:
    match x:
        case Some(xs):
            return len(xs)
        case None:
            return -1

export "C" def owned_opt_bools_echo(x: Option[List[Bool]]) -> Option[List[Bool]]:
    return x

export "C" def owned_opt_bools_make() -> Option[List[Bool]]:
    values: List[Bool] = [True, False, True]
    return Some(values)
"#,
    )
    .expect("write list option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libownedlistoptown.a");
    let llvm_archive = temp.path().join("libownedlistoptllvm.a");

    let build_owned = octo(Some("owned"))
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            owned_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_owned.status.success(),
        "owned library build failed: {}",
        stderr(&build_owned)
    );
    let build_llvm = octo(None)
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            llvm_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_llvm.status.success(),
        "llvm library build failed: {}",
        stderr(&build_llvm)
    );

    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );

    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct OctoStr { ptr: *mut u8, len: usize }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoIntList { ptr: *mut i64, len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoBoolList { ptr: *mut u8, len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoStrList { ptr: *mut OctoStr, len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoOptionIntList { tag: i64, value: OctoIntList }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoOptionBoolList { tag: i64, value: OctoBoolList }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoOptionStrList { tag: i64, value: OctoStrList }

unsafe extern "C" {
    fn owned_opt_list_len(x: OctoOptionIntList) -> i64;
    fn owned_opt_list_echo(x: OctoOptionIntList) -> OctoOptionIntList;
    fn owned_opt_list_make() -> OctoOptionIntList;
    fn owned_opt_str_list_join(x: OctoOptionStrList) -> OctoStr;
    fn owned_opt_strs_echo(x: OctoOptionStrList) -> OctoOptionStrList;
    fn owned_opt_strs_make() -> OctoOptionStrList;
    fn owned_opt_bool_len(x: OctoOptionBoolList) -> i64;
    fn owned_opt_bools_echo(x: OctoOptionBoolList) -> OctoOptionBoolList;
    fn owned_opt_bools_make() -> OctoOptionBoolList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}

fn alloc_bytes(bytes: &[u8]) -> OctoStr {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) }
    }
    OctoStr { ptr, len: bytes.len() }
}

fn int_list(values: &[i64]) -> OctoIntList {
    let raw = unsafe { octo_alloc((values.len() * 8) as i64) as *mut i64 };
    for (index, value) in values.iter().enumerate() {
        unsafe { *raw.add(index) = *value }
    }
    OctoIntList { ptr: raw, len: values.len() as i64 }
}

fn opt_ints(values: &[i64]) -> OctoOptionIntList {
    OctoOptionIntList { tag: 0, value: int_list(values) }
}

fn no_ints() -> OctoOptionIntList {
    OctoOptionIntList { tag: 1, value: OctoIntList { ptr: std::ptr::null_mut(), len: 0 } }
}

fn bool_list(values: &[u8]) -> OctoBoolList {
    let raw = unsafe { octo_alloc(values.len() as i64) };
    for (index, value) in values.iter().enumerate() {
        unsafe { *raw.add(index) = *value }
    }
    OctoBoolList { ptr: raw, len: values.len() as i64 }
}

fn opt_bools(values: &[u8]) -> OctoOptionBoolList {
    OctoOptionBoolList { tag: 0, value: bool_list(values) }
}

fn no_bools() -> OctoOptionBoolList {
    OctoOptionBoolList { tag: 1, value: OctoBoolList { ptr: std::ptr::null_mut(), len: 0 } }
}

fn str_list(values: &[&str]) -> OctoStrList {
    let raw = unsafe { octo_alloc((values.len() * 16) as i64) as *mut OctoStr };
    for (index, value) in values.iter().enumerate() {
        unsafe { *raw.add(index) = alloc_bytes(value.as_bytes()) }
    }
    OctoStrList { ptr: raw, len: values.len() as i64 }
}

fn opt_strs(values: &[&str]) -> OctoOptionStrList {
    OctoOptionStrList { tag: 0, value: str_list(values) }
}

fn no_strs() -> OctoOptionStrList {
    OctoOptionStrList { tag: 1, value: OctoStrList { ptr: std::ptr::null_mut(), len: 0 } }
}

fn take_str(value: OctoStr) -> String {
    let bytes = if value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(value.ptr, value.len) }.to_vec()
    };
    unsafe { octo_free(value.ptr) };
    String::from_utf8(bytes).expect("utf-8")
}

fn show_ints(value: OctoOptionIntList) -> String {
    if value.tag != 0 {
        return "none".to_string();
    }
    let count = value.value.len as usize;
    let mut out = String::new();
    for index in 0..count {
        out.push_str(&format!("{}", unsafe { *value.value.ptr.add(index) }));
        if index + 1 < count {
            out.push(',');
        }
    }
    unsafe { octo_free(value.value.ptr as *mut u8) };
    out
}

fn show_bools(value: OctoOptionBoolList) -> String {
    if value.tag != 0 {
        return "none".to_string();
    }
    let count = value.value.len as usize;
    let mut out = String::new();
    for index in 0..count {
        out.push(if unsafe { *value.value.ptr.add(index) } != 0 { 'T' } else { 'F' });
    }
    unsafe { octo_free(value.value.ptr) };
    out
}

fn show_strs(value: OctoOptionStrList) -> String {
    if value.tag != 0 {
        return "none".to_string();
    }
    let count = value.value.len as usize;
    let mut out = String::new();
    for index in 0..count {
        let item = take_str(unsafe { *value.value.ptr.add(index) });
        out.push_str(&item);
        if index + 1 < count {
            out.push('|');
        }
    }
    unsafe { octo_free(value.value.ptr as *mut u8) };
    out
}

fn main() {
    unsafe {
        println!("{}", owned_opt_list_len(opt_ints(&[1, 2, 3])));
        println!("{}", owned_opt_list_len(no_ints()));
        println!("{}", owned_opt_list_len(opt_ints(&[])));
        println!("{}", show_ints(owned_opt_list_echo(opt_ints(&[7, 8]))));
        println!("{}", show_ints(owned_opt_list_echo(no_ints())));
        println!("{}", show_ints(owned_opt_list_make()));
        println!("{}", take_str(owned_opt_str_list_join(opt_strs(&["a", "bb"]))));
        println!("{}", take_str(owned_opt_str_list_join(opt_strs(&[]))));
        println!("{}", take_str(owned_opt_str_list_join(no_strs())));
        println!("{}", show_bools(owned_opt_bools_make()));
        println!("{}", show_bools(owned_opt_bools_echo(opt_bools(&[0, 1]))));
        println!("{}", show_bools(owned_opt_bools_echo(no_bools())));
        println!("{}", owned_opt_bool_len(opt_bools(&[1, 0, 1])));
        println!("{}", owned_opt_bool_len(no_bools()));
        println!("{}", show_strs(owned_opt_strs_make()));
        println!("{}", show_strs(owned_opt_strs_echo(opt_strs(&["p", "qq"]))));
        println!("{}", show_strs(owned_opt_strs_echo(no_strs())));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write host fixture");

    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };

    let owned_host = compile_host("static=ownedlistoptown", "host-owned");
    let llvm_host = compile_host("static=ownedlistoptllvm", "host-llvm");

    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected =
        "3\n-1\n0\n7,8\nnone\n1,2\na|bb\n\nnone\nTFT\nFT\nnone\n3\n-1\nx|yy\np|qq\nnone\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_library_exports_scalar_enum_lists() {
    let temp = TempDir::new("library-scalar-enum-lists");
    let source = temp.path().join("owned_scalar_enum_lists.octo");
    fs::write(
        &source,
        r#"export "C" def count_some(xs: List[Option[Int]]) -> Int:
    n = 0
    for i in 0..len(xs):
        match xs[i]:
            case Some(_):
                n += 1
            case None:
                n += 0
    return n

export "C" def bump_opts(xs: List[Option[Int]]) -> List[Option[Int]]:
    out = xs.clone()
    for i in 0..len(out):
        match out[i]:
            case Some(v):
                out[i] = Some(v + 10)
            case None:
                out[i] = None
    return out

export "C" def count_true_opts(xs: List[Option[Bool]]) -> Int:
    n = 0
    for i in 0..len(xs):
        match xs[i]:
            case Some(v):
                if v:
                    n += 1
                else:
                    n += 0
            case None:
                n += 0
    return n

export "C" def flip_bools(xs: List[Option[Bool]]) -> List[Option[Bool]]:
    out = xs.clone()
    for i in 0..len(out):
        match out[i]:
            case Some(v):
                out[i] = Some(not v)
            case None:
                out[i] = None
    return out

export "C" def sum_res(xs: List[Result[Int, Bool]]) -> Int:
    n = 0
    for i in 0..len(xs):
        match xs[i]:
            case Ok(v):
                n += v
            case Err(b):
                if b:
                    n += 100
                else:
                    n += 1
    return n

export "C" def swap_res(xs: List[Result[Int, Bool]]) -> List[Result[Int, Bool]]:
    out = xs.clone()
    for i in 0..len(out):
        match out[i]:
            case Ok(v):
                out[i] = Err(v > 0)
            case Err(b):
                if b:
                    out[i] = Ok(1)
                else:
                    out[i] = Ok(0)
    return out

export "C" def make_opts() -> List[Option[Int]]:
    return [Some(1), None, Some(3)]

export "C" def deep_len(xs: List[List[Option[Int]]]) -> Int:
    n = 0
    for i in 0..len(xs):
        match xs[i][0]:
            case Some(v):
                n += v
            case None:
                n += 0
        match xs[i][1]:
            case Some(v):
                n += v
            case None:
                n += 0
    return n

export "C" def deep_make() -> List[List[Option[Int]]]:
    return [[Some(2), None], [Some(5), Some(6)]]

export "C" def opt_deep_len(x: Option[List[Option[Int]]]) -> Int:
    match x:
        case Some(xs):
            n = 0
            for i in 0..len(xs):
                match xs[i]:
                    case Some(v):
                        n += v
                    case None:
                        n += 0
            return n
        case None:
            return -1

export "C" def opt_deep_echo(x: Option[List[Option[Int]]]) -> Option[List[Option[Int]]]:
    return x

export "C" def make_opt_deep() -> Option[List[Option[Int]]]:
    xs: List[Option[Int]] = [Some(4), None]
    return Some(xs)
"#,
    )
    .expect("write scalar enum list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libscalarenumown.a");
    let llvm_archive = temp.path().join("libscalarenumllvm.a");

    let build_owned = octo(Some("owned"))
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            owned_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_owned.status.success(),
        "owned library build failed: {}",
        stderr(&build_owned)
    );
    let build_llvm = octo(None)
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            llvm_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_llvm.status.success(),
        "llvm library build failed: {}",
        stderr(&build_llvm)
    );

    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );

    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct OctoList { ptr: *mut i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct OctoOpt { tag: i64, payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct OctoRes { tag: i64, payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct OctoOptListOpt { tag: i64, value: OctoList }

unsafe extern "C" {
    fn count_some(xs: OctoList) -> i64;
    fn bump_opts(xs: OctoList) -> OctoList;
    fn count_true_opts(xs: OctoList) -> i64;
    fn flip_bools(xs: OctoList) -> OctoList;
    fn sum_res(xs: OctoList) -> i64;
    fn swap_res(xs: OctoList) -> OctoList;
    fn make_opts() -> OctoList;
    fn deep_len(xs: OctoList) -> i64;
    fn deep_make() -> OctoList;
    fn opt_deep_len(x: OctoOptListOpt) -> i64;
    fn opt_deep_echo(x: OctoOptListOpt) -> OctoOptListOpt;
    fn make_opt_deep() -> OctoOptListOpt;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}

fn alloc_opts(vals: &[OctoOpt]) -> OctoList {
    let ptr = unsafe { octo_alloc((vals.len() * 16) as i64) } as *mut OctoOpt;
    unsafe { std::ptr::copy_nonoverlapping(vals.as_ptr(), ptr, vals.len()) };
    OctoList { ptr: ptr as *mut i64, len: vals.len() as i64 }
}
fn take_opts(l: OctoList) -> Vec<(i64, i64)> {
    let v = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const OctoOpt, l.len as usize) }.iter().map(|o| (o.tag, o.payload)).collect::<Vec<_>>() };
    unsafe { octo_free(l.ptr as *mut u8) };
    v
}
fn opt(tag: i64, payload: i64) -> OctoOpt { OctoOpt { tag, payload } }
fn res(tag: i64, payload: i64) -> OctoRes { OctoRes { tag, payload } }
fn alloc_res(vals: &[OctoRes]) -> OctoList {
    let ptr = unsafe { octo_alloc((vals.len() * 16) as i64) } as *mut OctoRes;
    unsafe { std::ptr::copy_nonoverlapping(vals.as_ptr(), ptr, vals.len()) };
    OctoList { ptr: ptr as *mut i64, len: vals.len() as i64 }
}
fn take_res(l: OctoList) -> Vec<(i64, i64)> {
    let v = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const OctoRes, l.len as usize) }.iter().map(|o| (o.tag, o.payload)).collect::<Vec<_>>() };
    unsafe { octo_free(l.ptr as *mut u8) };
    v
}
fn show_opts(v: &[(i64, i64)]) -> String {
    v.iter().map(|(t,p)| if *t == 0 { format!("S{}", p) } else { "N".to_string() }).collect::<Vec<_>>().join(",")
}
fn show_res(v: &[(i64, i64)]) -> String {
    v.iter().map(|(t,p)| if *t == 0 { format!("O{}", p) } else { format!("E{}", p) }).collect::<Vec<_>>().join(",")
}
fn main() {
    unsafe {
        let xs = alloc_opts(&[opt(0, 1), opt(1, 99), opt(0, 3)]);
        println!("count_some={}", count_some(xs));
        let xs = alloc_opts(&[opt(0, 1), opt(1, 7), opt(0, 3)]);
        println!("bump={}", show_opts(&take_opts(bump_opts(xs))));
        let b = alloc_opts(&[
            opt(0, 1),
            opt(1, 1),
            opt(0, 0),
            opt(0, 1),
            opt(0, 2),
            opt(0, 4),
        ]);
        println!("count_true={}", count_true_opts(b));
        let b = alloc_opts(&[
            opt(0, 1),
            opt(1, 1),
            opt(0, 0),
            opt(0, 1),
            opt(0, 2),
            opt(0, 4),
        ]);
        println!("flip={}", show_opts(&take_opts(flip_bools(b))));
        let r = alloc_res(&[
            res(0, 5),
            res(1, 1),
            res(1, 0),
            res(0, 7),
            res(1, 2),
            res(1, 4),
        ]);
        println!("sum_res={}", sum_res(r));
        let r = alloc_res(&[
            res(0, 5),
            res(1, 1),
            res(1, 0),
            res(0, 0),
            res(1, 2),
            res(1, 4),
        ]);
        println!("swap={}", show_res(&take_res(swap_res(r))));
        println!("make={}", show_opts(&take_opts(make_opts())));
        let outer = {
            let inner0 = alloc_opts(&[opt(0, 2), opt(1, 9)]);
            let inner1 = alloc_opts(&[opt(0, 5), opt(0, 6)]);
            let ptr = octo_alloc(32) as *mut OctoList;
            std::ptr::write(ptr, inner0);
            std::ptr::write(ptr.add(1), inner1);
            OctoList { ptr: ptr as *mut i64, len: 2 }
        };
        println!("deep_len={}", deep_len(outer));
        let deep = deep_make();
        let rows = std::slice::from_raw_parts(deep.ptr as *const OctoList, deep.len as usize).to_vec();
        for row in rows {
            println!("row={}", show_opts(&take_opts(row)));
        }
        octo_free(deep.ptr as *mut u8);
        let some_deep = OctoOptListOpt { tag: 0, value: alloc_opts(&[opt(0, 4), opt(1, 0)]) };
        println!("opt_deep_len_some={}", opt_deep_len(some_deep));
        let none_deep = OctoOptListOpt { tag: 1, value: OctoList { ptr: std::ptr::null_mut(), len: 0 } };
        println!("opt_deep_len_none={}", opt_deep_len(none_deep));
        let echoed = opt_deep_echo(OctoOptListOpt { tag: 0, value: alloc_opts(&[opt(0, 8), opt(1, 0)]) });
        println!("opt_deep_echo={} {}", echoed.tag, show_opts(&take_opts(echoed.value)));
        let echoed_none = opt_deep_echo(OctoOptListOpt { tag: 1, value: OctoList { ptr: std::ptr::null_mut(), len: 0 } });
        println!("opt_deep_echo_none={}", echoed_none.tag);
        let made = make_opt_deep();
        println!("make_opt_deep={} {}", made.tag, show_opts(&take_opts(made.value)));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write host fixture");

    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };

    let owned_host = compile_host("static=scalarenumown", "host-owned");
    let llvm_host = compile_host("static=scalarenumllvm", "host-llvm");

    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "count_some=2\nbump=S11,N,S13\ncount_true=4\nflip=S0,N,S1,S0,S0,S0\nsum_res=313\nswap=E1,O1,O0,E0,O1,O1\nmake=S1,N,S3\ndeep_len=13\nrow=S2,N\nrow=S5,S6\nopt_deep_len_some=4\nopt_deep_len_none=-1\nopt_deep_echo=0 S8,N\nopt_deep_echo_none=1\nmake_opt_deep=0 S4,N\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_enum_lists_match_llvm() {
    let temp = TempDir::new("extern-scalar-enum-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoList { pub ptr: *mut i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoOption { pub tag: i64, pub payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoOptionList { pub tag: i64, pub value: OctoList }

unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}

fn read_opts(l: OctoList) -> Vec<OctoOption> {
    let v = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const OctoOption, l.len as usize) }.to_vec() };
    unsafe { octo_free(l.ptr as *mut u8) };
    v
}
fn write_opts(v: &[OctoOption]) -> OctoList {
    let ptr = unsafe { octo_alloc((v.len() * 16) as i64) } as *mut OctoOption;
    unsafe { std::ptr::copy_nonoverlapping(v.as_ptr(), ptr, v.len()) };
    OctoList { ptr: ptr as *mut i64, len: v.len() as i64 }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_opts_count(xs: OctoList) -> i64 {
    read_opts(xs).iter().filter(|o| o.tag == 0).count() as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_opts_inc(xs: OctoList) -> OctoList {
    let out: Vec<OctoOption> = read_opts(xs).into_iter().map(|o| if o.tag == 0 { OctoOption { tag: 0, payload: o.payload + 1 } } else { OctoOption { tag: 1, payload: 0 } }).collect();
    write_opts(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_bools_not(xs: OctoList) -> OctoList {
    let out: Vec<OctoOption> = read_opts(xs).into_iter().map(|o| if o.tag == 0 { OctoOption { tag: 0, payload: if o.payload == 0 { 1 } else { 0 } } } else { OctoOption { tag: 1, payload: 0 } }).collect();
    write_opts(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_res_inc(xs: OctoList) -> OctoList {
    let out: Vec<OctoOption> = read_opts(xs).into_iter().map(|o| if o.tag == 0 { OctoOption { tag: 0, payload: o.payload + 1 } } else { OctoOption { tag: 1, payload: if o.payload == 0 { 1 } else { 0 } } }).collect();
    write_opts(&out)
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_bools_raw() -> OctoList {
    write_opts(&[
        OctoOption { tag: 0, payload: 2 },
        OctoOption { tag: 0, payload: 4 },
        OctoOption { tag: 0, payload: 0 },
        OctoOption { tag: 1, payload: 3 },
    ])
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_list_sum(x: OctoOptionList) -> i64 {
    if x.tag != 0 { return -1; }
    let opts = read_opts(x.value);
    opts.iter().filter(|o| o.tag == 0).map(|o| o.payload).sum()
}
"#,
    )
    .expect("write scalar enum list bridge");
    let bridge = temp.path().join("libocto_scalar_enum_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );

    let source = temp.path().join("extern_scalar_enum_lists.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opts_count(xs: List[Option[Int]]) -> Int
    def rs_opts_inc(xs: List[Option[Int]]) -> List[Option[Int]]
    def rs_bools_not(xs: List[Option[Bool]]) -> List[Option[Bool]]
    def rs_res_inc(xs: List[Result[Int, Bool]]) -> List[Result[Int, Bool]]
    def rs_bools_raw() -> List[Option[Bool]]
    def rs_opt_list_sum(x: Option[List[Option[Int]]]) -> Int

def main():
    xs: List[Option[Int]] = [Some(1), None, Some(3)]
    print(rs_opts_count(xs.clone()))
    ys = rs_opts_inc(xs)
    for i in 0..len(ys):
        match ys[i]:
            case Some(v):
                print(v)
            case None:
                print(-1)
    bs: List[Option[Bool]] = [Some(True), None, Some(False)]
    flipped = rs_bools_not(bs)
    for i in 0..len(flipped):
        match flipped[i]:
            case Some(v):
                print(v)
            case None:
                print(True)
    rs: List[Result[Int, Bool]] = [Ok(5), Err(True), Err(False)]
    updated = rs_res_inc(rs)
    for i in 0..len(updated):
        match updated[i]:
            case Ok(v):
                print(v)
            case Err(b):
                if b:
                    print(100)
                else:
                    print(0)
    raw = rs_bools_raw()
    for i in 0..len(raw):
        match raw[i]:
            case Some(v):
                if v:
                    print(1)
                else:
                    print(0)
            case None:
                print(-1)
    opt: Option[List[Option[Int]]] = Some([Some(2), None, Some(7)])
    print(rs_opt_list_sum(opt))
    none_opt: Option[List[Option[Int]]] = None
    print(rs_opt_list_sum(none_opt))
"#,
    )
    .expect("write extern scalar enum list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");

    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "2\n2\n-1\n4\nfalse\ntrue\ntrue\n6\n0\n100\n1\n1\n0\n-1\n9\n-1\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_extern_c_nested_lists_match_llvm() {
    let temp = TempDir::new("extern-nested-lists");
    let bridge_source = repo_root().join("examples/rust_bridge/src/lib.rs");
    let bridge = temp.path().join("libocto_owned_nested_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );

    let source = temp.path().join("extern_nested_lists.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_nested_sum(xs: List[List[Int]]) -> Int
    def rs_nested_double(xs: List[List[Int]]) -> List[List[Int]]
    def rs_nested_str_join(xs: List[List[Str]]) -> Str
    def rs_nested_str_wrap(xs: List[List[Str]]) -> List[List[Str]]

def main():
    print(rs_nested_sum([[1, 2], [3, 4, 5]]))
    print(rs_nested_sum([]))
    doubled = rs_nested_double([[1, 2], [3]])
    print(len(doubled))
    print(doubled[0][1])
    print(doubled[1][0])
    print(rs_nested_str_join([["a", "b"], ["c"]]))
    print(rs_nested_str_join([]))
    wrapped = rs_nested_str_wrap([["x", "y"], ["z"]])
    print(len(wrapped))
    print(wrapped[0][1])
    print(wrapped[1][0])
"#,
    )
    .expect("write nested extern fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");

    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "15\n0\n2\n4\n6\na,b/c\n\n2\ny!\nz!\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_nested_lists() {
    let temp = TempDir::new("library-nested-lists");
    let source = temp.path().join("owned_nested_lists.octo");
    fs::write(
        &source,
        r#"export "C" def owned_nested_sum(xs: List[List[Int]]) -> Int:
    total = 0
    for i in 0..len(xs):
        row = xs[i].clone()
        for j in 0..len(row):
            total += row[j]
    return total

export "C" def owned_nested_echo(xs: List[List[Int]]) -> List[List[Int]]:
    return xs

export "C" def owned_nested_make() -> List[List[Int]]:
    return [[1, 2], [3]]

export "C" def owned_nested_bool_echo(xs: List[List[Bool]]) -> List[List[Bool]]:
    return xs

export "C" def owned_nested_bool_make() -> List[List[Bool]]:
    return [[True, False], [False]]

export "C" def owned_nested_str_join(xs: List[List[Str]]) -> Str:
    if len(xs) == 0:
        return ""
    return xs[0][0] + "," + xs[0][1] + ";" + xs[1][0]

export "C" def owned_nested_str_echo(xs: List[List[Str]]) -> List[List[Str]]:
    return xs

export "C" def owned_nested_str_make() -> List[List[Str]]:
    return [["a", "b"], []]

export "C" def owned_nested_opt_len(x: Option[List[List[Int]]]) -> Int:
    match x:
        case Some(rows):
            return len(rows)
        case None:
            return -1

export "C" def owned_nested_opt_echo(x: Option[List[List[Int]]]) -> Option[List[List[Int]]]:
    return x

export "C" def owned_nested_opt_make() -> Option[List[List[Int]]]:
    return Some([[4, 5], [6]])
"#,
    )
    .expect("write nested list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libownednestedowned.a");
    let llvm_archive = temp.path().join("libownednestedllvm.a");

    let build_owned = octo(Some("owned"))
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            owned_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_owned.status.success(),
        "owned library build failed: {}",
        stderr(&build_owned)
    );
    let build_llvm = octo(None)
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            llvm_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_llvm.status.success(),
        "llvm library build failed: {}",
        stderr(&build_llvm)
    );

    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );

    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct OctoIntList { ptr: *mut i64, len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoIntListList { ptr: *mut OctoIntList, len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoBoolList { ptr: *mut u8, len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoBoolListList { ptr: *mut OctoBoolList, len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoStr { ptr: *mut u8, len: usize }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoStrList { ptr: *mut OctoStr, len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoStrListList { ptr: *mut OctoStrList, len: i64 }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoOptionNested { tag: i64, value: OctoIntListList }

unsafe extern "C" {
    fn owned_nested_sum(xs: OctoIntListList) -> i64;
    fn owned_nested_echo(xs: OctoIntListList) -> OctoIntListList;
    fn owned_nested_make() -> OctoIntListList;
    fn owned_nested_bool_echo(xs: OctoBoolListList) -> OctoBoolListList;
    fn owned_nested_bool_make() -> OctoBoolListList;
    fn owned_nested_str_join(xs: OctoStrListList) -> OctoStr;
    fn owned_nested_str_echo(xs: OctoStrListList) -> OctoStrListList;
    fn owned_nested_str_make() -> OctoStrListList;
    fn owned_nested_opt_len(x: OctoOptionNested) -> i64;
    fn owned_nested_opt_echo(x: OctoOptionNested) -> OctoOptionNested;
    fn owned_nested_opt_make() -> OctoOptionNested;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}

fn int_list(values: &[i64]) -> OctoIntList {
    let ptr = unsafe { octo_alloc((values.len() * 8) as i64) } as *mut i64;
    for (index, value) in values.iter().enumerate() {
        unsafe { *ptr.add(index) = *value };
    }
    OctoIntList { ptr, len: values.len() as i64 }
}

fn nested_ints(rows: &[&[i64]]) -> OctoIntListList {
    let ptr = unsafe { octo_alloc((rows.len() * 16) as i64) } as *mut OctoIntList;
    for (index, row) in rows.iter().enumerate() {
        unsafe { *ptr.add(index) = int_list(row) };
    }
    OctoIntListList { ptr, len: rows.len() as i64 }
}

fn take_ints(value: OctoIntList) -> Vec<i64> {
    let out = if value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(value.ptr, value.len as usize) }.to_vec()
    };
    unsafe { octo_free(value.ptr as *mut u8) };
    out
}

fn take_nested_ints(value: OctoIntListList) -> Vec<Vec<i64>> {
    let rows = if value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(value.ptr, value.len as usize) }.to_vec()
    };
    let out = rows.into_iter().map(take_ints).collect();
    unsafe { octo_free(value.ptr as *mut u8) };
    out
}

fn show_ints(rows: &[Vec<i64>]) -> String {
    rows.iter()
        .map(|row| {
            row.iter()
                .map(|value| value.to_string())
                .collect::<Vec<_>>()
                .join(",")
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn bool_list(values: &[u8]) -> OctoBoolList {
    let ptr = unsafe { octo_alloc(values.len() as i64) };
    for (index, value) in values.iter().enumerate() {
        unsafe { *ptr.add(index) = *value };
    }
    OctoBoolList { ptr, len: values.len() as i64 }
}

fn nested_bools(rows: &[&[u8]]) -> OctoBoolListList {
    let ptr = unsafe { octo_alloc((rows.len() * 16) as i64) } as *mut OctoBoolList;
    for (index, row) in rows.iter().enumerate() {
        unsafe { *ptr.add(index) = bool_list(row) };
    }
    OctoBoolListList { ptr, len: rows.len() as i64 }
}

fn take_bools(value: OctoBoolList) -> Vec<u8> {
    let out = if value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(value.ptr, value.len as usize) }.to_vec()
    };
    unsafe { octo_free(value.ptr) };
    out
}

fn take_nested_bools(value: OctoBoolListList) -> Vec<Vec<u8>> {
    let rows = if value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(value.ptr, value.len as usize) }.to_vec()
    };
    let out = rows.into_iter().map(take_bools).collect();
    unsafe { octo_free(value.ptr as *mut u8) };
    out
}

fn show_bools(rows: &[Vec<u8>]) -> String {
    rows.iter()
        .map(|row| {
            row.iter()
                .map(|value| if *value != 0 { 'T' } else { 'F' })
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join(";")
}

fn alloc_bytes(bytes: &[u8]) -> OctoStr {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    OctoStr { ptr, len: bytes.len() }
}

fn str_list(values: &[&[u8]]) -> OctoStrList {
    let ptr = unsafe { octo_alloc((values.len() * 16) as i64) } as *mut OctoStr;
    for (index, value) in values.iter().enumerate() {
        unsafe { *ptr.add(index) = alloc_bytes(value) };
    }
    OctoStrList { ptr, len: values.len() as i64 }
}

fn nested_strs(rows: &[&[&[u8]]]) -> OctoStrListList {
    let ptr = unsafe { octo_alloc((rows.len() * 16) as i64) } as *mut OctoStrList;
    for (index, row) in rows.iter().enumerate() {
        unsafe { *ptr.add(index) = str_list(row) };
    }
    OctoStrListList { ptr, len: rows.len() as i64 }
}

fn take_str(value: OctoStr) -> String {
    let bytes = if value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(value.ptr, value.len) }.to_vec()
    };
    unsafe { octo_free(value.ptr) };
    String::from_utf8(bytes).expect("utf-8")
}

fn take_str_list(value: OctoStrList) -> Vec<String> {
    let items = if value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(value.ptr, value.len as usize) }.to_vec()
    };
    let out = items.into_iter().map(take_str).collect();
    unsafe { octo_free(value.ptr as *mut u8) };
    out
}

fn take_nested_strs(value: OctoStrListList) -> Vec<Vec<String>> {
    let rows = if value.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(value.ptr, value.len as usize) }.to_vec()
    };
    let out = rows.into_iter().map(take_str_list).collect();
    unsafe { octo_free(value.ptr as *mut u8) };
    out
}

fn show_strs(rows: &[Vec<String>]) -> String {
    rows.iter()
        .map(|row| row.join(","))
        .collect::<Vec<_>>()
        .join(";")
}

fn opt_nested(rows: &[&[i64]]) -> OctoOptionNested {
    OctoOptionNested { tag: 0, value: nested_ints(rows) }
}

fn no_nested() -> OctoOptionNested {
    OctoOptionNested {
        tag: 1,
        value: OctoIntListList { ptr: std::ptr::null_mut(), len: 0 },
    }
}

fn show_opt_nested(value: OctoOptionNested) -> String {
    if value.tag != 0 {
        return "none".to_string();
    }
    show_ints(&take_nested_ints(value.value))
}

fn main() {
    unsafe {
        println!("{}", owned_nested_sum(nested_ints(&[&[1, 2], &[3, 4, 5]])));
        println!("{}", owned_nested_sum(nested_ints(&[])));
        println!("{}", show_ints(&take_nested_ints(owned_nested_echo(nested_ints(&[&[7, 8], &[]])))));
        println!("{}", show_ints(&take_nested_ints(owned_nested_make())));
        println!("{}", show_bools(&take_nested_bools(owned_nested_bool_echo(nested_bools(&[&[1, 0], &[0, 1, 0]])))));
        println!("{}", show_bools(&take_nested_bools(owned_nested_bool_make())));
        println!("{}", take_str(owned_nested_str_join(nested_strs(&[&[b"a", b"b"], &[b"c"]]))));
        println!("{}", take_str(owned_nested_str_join(nested_strs(&[]))));
        println!("{}", show_strs(&take_nested_strs(owned_nested_str_echo(nested_strs(&[&[b"x", b"y"], &[]])))));
        println!("{}", show_strs(&take_nested_strs(owned_nested_str_make())));
        println!("{}", owned_nested_opt_len(opt_nested(&[&[4, 5], &[6]])));
        println!("{}", owned_nested_opt_len(no_nested()));
        println!("{}", show_opt_nested(owned_nested_opt_echo(opt_nested(&[&[7, 8], &[]]))));
        println!("{}", show_opt_nested(owned_nested_opt_echo(no_nested())));
        println!("{}", show_opt_nested(owned_nested_opt_make()));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write host fixture");

    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };

    let owned_host = compile_host("static=ownednestedowned", "host-owned");
    let llvm_host = compile_host("static=ownednestedllvm", "host-llvm");

    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected =
        "15\n0\n7,8;\n1,2;3\nTF;FTF\nTF;F\na,b;c\n\nx,y;\na,b;\n2\n-1\n7,8;\nnone\n4,5;6\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_wide_aggregates_and_stack_arguments_match_llvm() {
    let temp = TempDir::new("wide-stack");
    let source = temp.path().join("wide.octo");
    let fields: Vec<String> = (0..40).map(|i| format!("    f{i}: Int")).collect();
    let ctor_args: Vec<String> = (0..40).map(|i| (i + 1).to_string()).collect();
    let sum_fields: Vec<String> = (0..40).map(|i| format!("w.f{i}")).collect();
    let vector_items: Vec<String> = (1..=16).map(|i| i.to_string()).collect();
    let text = format!(
        "struct Wide:\n{}\n\nenum Big:\n    Small\n    Huge(Wide)\n\ndef sum_wide(w: Wide) -> Int:\n    return {}\n\ndef ten(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int, h: Int, i: Int, j: Int) -> Int:\n    return a + b + c + d + e + f + g + h + i + j\n\ndef many(prefix: Str, w: Wide, tail: Int) -> Int:\n    return len(prefix) + sum_wide(w) + tail\n\ndef mix(a: Int, b: Int, c: Int, d: Int, e: Int, s: Str, w: Wide, t: Int) -> Int:\n    return a + b + c + d + e + len(s) + sum_wide(w) + t\n\ndef make_wide(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) -> Wide:\n    return Wide(a + b + c + d + e + f, {})\n\ndef main():\n    w = Wide({})\n    print(sum_wide(w.clone()))\n    print(ten(1, 2, 3, 4, 5, 6, 7, 8, 9, 10))\n    print(many(\"abc\", w.clone(), 7))\n    print(mix(1, 2, 3, 4, 5, \"xy\", w.clone(), 9))\n    mw = make_wide(1, 2, 3, 4, 5, 6)\n    print(mw.f0 + mw.f39)\n    b = Big.Huge(w.clone())\n    match b.clone():\n        case Big.Small:\n            print(-1)\n        case Big.Huge(inner):\n            print(inner.f0 + inner.f39)\n    big = (w.clone(), 5)\n    print(big.0.f1 + big.1)\n    v: Vector[Int, 16] = [{}]\n    print(v[0] + v[15])\n",
        fields.join("\n"),
        sum_fields.join(" + "),
        ctor_args
            .iter()
            .skip(1)
            .cloned()
            .collect::<Vec<_>>()
            .join(", "),
        ctor_args.join(", "),
        vector_items.join(", ")
    );
    fs::write(&source, text).expect("write wide fixture");
    let source_str = source.to_str().expect("utf-8 path");

    let llvm = octo(None)
        .args(["run", source_str])
        .output()
        .expect("llvm run");
    let owned = octo(Some("owned"))
        .args(["run", source_str])
        .output()
        .expect("owned run");
    assert_eq!(
        owned.status.code(),
        llvm.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned)
    );
    assert_eq!(stdout(&owned), stdout(&llvm), "stdout mismatch");
    assert_eq!(stderr(&owned), stderr(&llvm), "stderr mismatch");
    assert_eq!(stdout(&owned), "820\n55\n830\n846\n61\n41\n7\n17\n");

    let exe = temp.path().join("wide-owned");
    let build = octo(Some("owned"))
        .args(["build", source_str, "-o", exe.to_str().unwrap()])
        .output()
        .expect("owned build starts");
    assert!(
        build.status.success(),
        "owned wide build failed: {}",
        stderr(&build)
    );
    let ran = Command::new(&exe).output().expect("wide exe runs");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(stdout(&ran), "820\n55\n830\n846\n61\n41\n7\n17\n");
}

fn underlying_clang() -> String {
    match std::env::var("OCTO_CLANG") {
        Ok(value) if !value.trim().is_empty() => value.trim().to_string(),
        _ => "clang-19".to_string(),
    }
}

fn write_clang_wrapper(dir: &Path) -> PathBuf {
    let path = dir.join("clang-wrap.sh");
    let clang = underlying_clang();
    fs::write(
        &path,
        format!("#!/bin/sh\nprintf '%s\\n' \"$*\" >> \"$OCTO_CLANG_LOG\"\nexec {clang} \"$@\"\n"),
    )
    .expect("write clang wrapper");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).expect("chmod clang wrapper");
    }
    path
}

#[test]
fn owned_executable_cache_is_isolated_and_reused() {
    let temp = TempDir::new("cache");
    let cache = temp.path().join("cache");
    let log = temp.path().join("clang.log");
    let wrapper = write_clang_wrapper(temp.path());
    let out = temp.path().join("out");
    let out_str = out.to_str().expect("utf-8 path");

    let build = |output: &str| {
        let result = Command::new(env!("CARGO_BIN_EXE_octo"))
            .current_dir(repo_root())
            .env_remove("OCTO_RUNTIME")
            .env_remove("OCTO_CACHE")
            .env("OCTO_CACHE_DIR", &cache)
            .env("OCTO_CLANG", &wrapper)
            .env("OCTO_CLANG_LOG", &log)
            .env("OCTO_BACKEND", "owned")
            .args(["build", "tests/run/hello/input.octo", "-o", output])
            .output()
            .expect("octo build starts");
        assert!(
            result.status.success(),
            "owned build failed: {}",
            stderr(&result)
        );
    };

    build(out_str);
    let first = fs::read_to_string(&log).expect("read first clang log");
    let first_compiles = first
        .lines()
        .filter(|line| !line.contains("--version"))
        .count();
    assert_eq!(first_compiles, 1, "first build log: {first}");

    build(out_str);
    let second = fs::read_to_string(&log).expect("read second clang log");
    let second_compiles = second
        .lines()
        .filter(|line| !line.contains("--version"))
        .count();
    assert_eq!(
        second_compiles, first_compiles,
        "warm owned build should reuse cached executable: {second}"
    );

    let entries: Vec<String> = fs::read_dir(&cache)
        .expect("cache dir exists")
        .map(|entry| {
            entry
                .expect("cache entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert!(
        entries.iter().any(|name| name.starts_with("exe-")),
        "cache entries: {entries:?}"
    );

    let built = Command::new(&out).output().expect("built executable runs");
    assert_eq!(built.status.code(), Some(0));
    assert_eq!(stdout(&built), "hello\n");
}

#[test]
fn owned_nested_place_chains_match_llvm() {
    let temp = TempDir::new("nested-places");
    let source = temp.path().join("nested_places.octo");
    fs::write(
        &source,
        "struct Box:\n    s: Str\n    p: (Int, Bool)\n\ndef main():\n    g: List[List[List[Int]]] = [[[1, 2], [3, 4]]]\n    g[0][0][0] = 9\n    g[0][0][1] += 5\n    g[0][1][0], g[0][0][0] = g[0][0][0], g[0][1][0]\n    print(g[0][0][0])\n    print(g[0][0][1])\n    print(g[0][1][0])\n    v: Vector[Int, 2] = [1, 2]\n    gv: List[List[Vector[Int, 2]]] = [[v]]\n    gv[0][0][1] = 7\n    gv[0][0][0] += 4\n    gv[0][0][0], gv[0][0][1] = gv[0][0][1], gv[0][0][0]\n    print(gv[0][0][0])\n    print(gv[0][0][1])\n    boxes: List[List[Box]] = [[Box(\"a\", (1, True))]]\n    boxes[0][0].s += \"!\"\n    boxes[0][0].p.0 += 5\n    print(boxes[0][0].s)\n    print(boxes[0][0].p.0)\n    sg: List[List[Str]] = [[\"x\", \"y\"]]\n    sg[0][0] += \"z\"\n    print(sg[0][0])\n    a: List[List[Int]] = [[1, 2], [3, 4]]\n    a[0][0], a[0][1] = a[0][1] + 1, a[0][0] + 2\n    print(a[0][0])\n    print(a[0][1])\n",
    )
    .expect("write nested place fixture");
    let source_str = source.to_str().expect("utf-8 path");

    let llvm = run(None, &["run", source_str]);
    let owned = run(Some("owned"), &["run", source_str]);
    assert_eq!(owned.status.code(), llvm.status.code(), "exit mismatch");
    assert_eq!(stdout(&owned), stdout(&llvm), "stdout mismatch");
    assert_eq!(stderr(&owned), stderr(&llvm), "stderr mismatch");
    assert_eq!(stdout(&owned), "3\n7\n9\n7\n5\na!\n6\nxz\n3\n3\n");

    let exe = temp.path().join("nested-places-owned");
    let build = octo(Some("owned"))
        .args(["build", source_str, "-o", exe.to_str().unwrap()])
        .output()
        .expect("owned build starts");
    assert!(
        build.status.success(),
        "owned nested-place build failed: {}",
        stderr(&build)
    );
    let ran = Command::new(&exe).output().expect("built exe runs");
    assert_eq!(ran.status.code(), Some(0));
    assert_eq!(stdout(&ran), "3\n7\n9\n7\n5\na!\n6\nxz\n3\n3\n");
}

#[test]
fn owned_separate_compilation_matches_llvm_and_reuses_module_cache() {
    let temp = TempDir::new("owned-multi-module");
    let source_dir = temp.path().join("modular");
    fs::create_dir_all(source_dir.join("lib")).expect("create modular dir");
    fs::write(
        source_dir.join("lib/math.octo"),
        "module math\n\npub def add(a: Int, b: Int) -> Int:\n    return a + b\n",
    )
    .expect("write math module");
    let source = source_dir.join("input.octo");
    fs::write(
        &source,
        "module app\nimport \"lib/math.octo\"\n\nexport \"C\" def app_scale(x: Int) -> Int:\n    return add(x, x)\n\ndef main():\n    print(add(20, 22))\n    print(app_scale(3))\n",
    )
    .expect("write app module");
    let source_str = source.to_str().expect("utf-8 path");

    let llvm = run(None, &["run", source_str]);
    let owned = run(Some("owned"), &["run", source_str]);
    assert_eq!(owned.status.code(), llvm.status.code(), "exit mismatch");
    assert_eq!(stdout(&owned), stdout(&llvm), "stdout mismatch");
    assert_eq!(stderr(&owned), stderr(&llvm), "stderr mismatch");
    assert_eq!(stdout(&owned), "42\n6\n");

    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        "unsafe extern \"C\" { fn app_scale(x: i64) -> i64; }\nfn main() { println!(\"{}\", unsafe { app_scale(21) }); }\n",
    )
    .expect("write host");
    let owned_archive = temp.path().join("libownedmod.a");
    let llvm_archive = temp.path().join("libllvmmod.a");
    for (backend, output) in [
        (None, llvm_archive.to_str().unwrap()),
        (Some("owned"), owned_archive.to_str().unwrap()),
    ] {
        let build = octo(backend)
            .args(["build", source_str, "--library", "-o", output])
            .output()
            .expect("octo library build starts");
        assert!(
            build.status.success(),
            "library build failed ({backend:?}): {}",
            stderr(&build)
        );
    }
    let _host_runtime = host_runtime(&temp);
    let llvm_host = compile_host_exe(&host_source, &temp, "llvmmod", "llvm-mod-host");
    let owned_host = compile_host_exe(&host_source, &temp, "ownedmod", "owned-mod-host");
    let llvm_run = Command::new(&llvm_host).output().expect("llvm host runs");
    let owned_run = Command::new(&owned_host).output().expect("owned host runs");
    assert_eq!(stdout(&owned_run), "42\n");
    assert_eq!(stdout(&llvm_run), "42\n");
    assert_eq!(owned_run.status.code(), Some(0));

    let wrapper = write_clang_wrapper(temp.path());
    let run_cached = |cache: &Path, log: &Path, extra: &[&str], output: &str| {
        let result = Command::new(env!("CARGO_BIN_EXE_octo"))
            .current_dir(repo_root())
            .env_remove("OCTO_RUNTIME")
            .env_remove("OCTO_CACHE")
            .env("OCTO_CACHE_DIR", cache)
            .env("OCTO_CLANG", &wrapper)
            .env("OCTO_CLANG_LOG", log)
            .env("OCTO_BACKEND", "owned")
            .args(["build", source_str])
            .args(extra)
            .args(["-o", output])
            .output()
            .expect("octo cached build starts");
        assert!(
            result.status.success(),
            "cached build failed: {}",
            stderr(&result)
        );
    };
    let compile_count = |log: &Path| {
        fs::read_to_string(log)
            .map(|text| {
                text.lines()
                    .filter(|line| !line.contains("--version"))
                    .count()
            })
            .unwrap_or(0)
    };

    let exe_cache = temp.path().join("exe-cache");
    let exe_log = temp.path().join("exe-clang.log");
    let exe_out = temp.path().join("owned-mod-exe");
    let exe_out_str = exe_out.to_str().expect("utf-8 path");
    run_cached(&exe_cache, &exe_log, &[], exe_out_str);
    assert_eq!(compile_count(&exe_log), 3, "two module objects plus link");
    run_cached(&exe_cache, &exe_log, &[], exe_out_str);
    assert_eq!(
        compile_count(&exe_log),
        3,
        "warm separate-compilation exe build should reuse cached executable"
    );
    let exe_entries: Vec<String> = fs::read_dir(&exe_cache)
        .expect("exe cache exists")
        .map(|entry| {
            entry
                .expect("cache entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert!(
        exe_entries.iter().any(|name| name.starts_with("oexe-")),
        "cache entries: {exe_entries:?}"
    );
    assert_eq!(
        exe_entries
            .iter()
            .filter(|name| name.starts_with("oobj-"))
            .count(),
        2,
        "cache entries: {exe_entries:?}"
    );
    let built = Command::new(&exe_out).output().expect("built exe runs");
    assert_eq!(built.status.code(), Some(0));
    assert_eq!(stdout(&built), "42\n6\n");

    let lib_cache = temp.path().join("lib-cache");
    let lib_log = temp.path().join("lib-clang.log");
    let lib_out = temp.path().join("libownedcached.a");
    let lib_out_str = lib_out.to_str().expect("utf-8 path");
    run_cached(&lib_cache, &lib_log, &["--library"], lib_out_str);
    assert_eq!(compile_count(&lib_log), 2, "two module library objects");
    run_cached(&lib_cache, &lib_log, &["--library"], lib_out_str);
    assert_eq!(
        compile_count(&lib_log),
        2,
        "warm separate-compilation library build should reuse cached archive"
    );
    let lib_entries: Vec<String> = fs::read_dir(&lib_cache)
        .expect("lib cache exists")
        .map(|entry| {
            entry
                .expect("cache entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert!(
        lib_entries.iter().any(|name| name.starts_with("olib-")),
        "cache entries: {lib_entries:?}"
    );
    assert_eq!(
        lib_entries
            .iter()
            .filter(|name| name.starts_with("olobj-"))
            .count(),
        2,
        "cache entries: {lib_entries:?}"
    );
}

#[test]
fn owned_library_exports_affine_enum_lists() {
    let temp = TempDir::new("library-affine-enum-lists");
    let source = temp.path().join("owned_affine_enum_lists.octo");
    fs::write(
        &source,
        r#"export "C" def count_opts(xs: List[Option[Str]]) -> Int:
    n = 0
    for i in 0..len(xs):
        match xs[i].clone():
            case Some(s):
                n += len(s)
            case None:
                n += 0
    return n

export "C" def tag_opts(xs: List[Option[Str]]) -> List[Option[Str]]:
    out = xs.clone()
    for i in 0..len(out):
        match out[i].clone():
            case Some(s):
                out[i] = Some(s + "!")
            case None:
                out[i] = None
    return out

export "C" def make_opts() -> List[Option[Str]]:
    return [Some("lit"), None, Some("a" + "b")]

export "C" def sum_res(xs: List[Result[Str, Str]]) -> Int:
    n = 0
    for i in 0..len(xs):
        match xs[i].clone():
            case Ok(s):
                n += len(s)
            case Err(e):
                n += 100 + len(e)
    return n

export "C" def swap_res(xs: List[Result[Str, Str]]) -> List[Result[Str, Str]]:
    out = xs.clone()
    for i in 0..len(out):
        match out[i].clone():
            case Ok(s):
                out[i] = Err("E" + s)
            case Err(e):
                out[i] = Ok("O" + e)
    return out

export "C" def echo_res(xs: List[Result[Str, Str]]) -> List[Result[Str, Str]]:
    return xs

export "C" def make_res() -> List[Result[Str, Str]]:
    return [Ok("k"), Err("bad" + "!")]
"#,
    )
    .expect("write affine enum list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libaffineenumown.a");
    let llvm_archive = temp.path().join("libaffineenumllvm.a");
    let build_owned = octo(Some("owned"))
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            owned_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_owned.status.success(),
        "owned library build failed: {}",
        stderr(&build_owned)
    );
    let build_llvm = octo(None)
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            llvm_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_llvm.status.success(),
        "llvm library build failed: {}",
        stderr(&build_llvm)
    );
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct OctoList { ptr: *mut i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CStr { ptr: *mut u8, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CEnumStr { tag: i64, s: CStr }

unsafe extern "C" {
    fn count_opts(xs: OctoList) -> i64;
    fn tag_opts(xs: OctoList) -> OctoList;
    fn make_opts() -> OctoList;
    fn sum_res(xs: OctoList) -> i64;
    fn swap_res(xs: OctoList) -> OctoList;
    fn echo_res(xs: OctoList) -> OctoList;
    fn make_res() -> OctoList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}

fn alloc_str(s: &str) -> CStr {
    let p = unsafe { octo_alloc(s.len() as i64) };
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
    CStr { ptr: p, len: s.len() as i64 }
}
fn alloc_rows(vals: &[CEnumStr]) -> OctoList {
    let size = std::mem::size_of::<CEnumStr>() * vals.len();
    let p = unsafe { octo_alloc(size as i64) } as *mut CEnumStr;
    unsafe { std::ptr::copy_nonoverlapping(vals.as_ptr(), p, vals.len()) };
    OctoList { ptr: p as *mut i64, len: vals.len() as i64 }
}
fn take_rows(l: OctoList, option: bool) -> Vec<(i64, String)> {
    let v: Vec<CEnumStr> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const CEnumStr, l.len as usize) }.to_vec() };
    let out = v.iter().map(|r| {
        if r.tag == 0 || !option {
            let bytes = if r.s.ptr.is_null() || r.s.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(r.s.ptr, r.s.len as usize) }.to_vec() };
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (if r.tag == 0 { 0 } else { 1 }, String::from_utf8(bytes).unwrap())
        } else {
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (1, String::new())
        }
    }).collect();
    unsafe { octo_free(l.ptr as *mut u8) };
    out
}
fn show(v: &[(i64, String)], option: bool) -> String {
    v.iter().map(|(t, s)| if option {
        if *t == 0 { format!("S{}", s) } else { "N".to_string() }
    } else if *t == 0 { format!("O{}", s) } else { format!("E{}", s) }).collect::<Vec<_>>().join(",")
}
fn main() {
    unsafe {
        let xs = alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("ab") }, CEnumStr { tag: 7, s: CStr { ptr: std::ptr::null_mut(), len: 0 } }, CEnumStr { tag: 0, s: alloc_str("") }]);
        println!("count={}", count_opts(xs));
        let xs = alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("x") }, CEnumStr { tag: 2, s: CStr { ptr: std::ptr::null_mut(), len: 0 } }]);
        println!("tag={}", show(&take_rows(tag_opts(xs), true), true));
        println!("make={}", show(&take_rows(make_opts(), true), true));
        let rs = alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("ok") }, CEnumStr { tag: 5, s: alloc_str("no") }]);
        println!("sum={}", sum_res(rs));
        let rs = alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("k") }, CEnumStr { tag: 1, s: alloc_str("bad") }]);
        println!("swap={}", show(&take_rows(swap_res(rs), false), false));
        let rs = alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("") }, CEnumStr { tag: 1, s: alloc_str("e") }]);
        println!("echo={}", show(&take_rows(echo_res(rs), false), false));
        println!("mres={}", show(&take_rows(make_res(), false), false));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=affineenumown", "host-owned");
    let llvm_host = compile_host("static=affineenumllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected =
        "count=2\ntag=Sx!,N\nmake=Slit,N,Sab\nsum=104\nswap=EEk,OObad\necho=O,Ee\nmres=Ok,Ebad!\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_affine_enum_lists_match_llvm() {
    let temp = TempDir::new("extern-affine-enum-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoList { pub ptr: *mut i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStr { pub ptr: *mut u8, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CEnumStr { pub tag: i64, pub s: CStr }

unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn read_rows(l: OctoList, option: bool) -> Vec<(i64, Vec<u8>)> {
    let v: Vec<CEnumStr> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const CEnumStr, l.len as usize) }.to_vec() };
    let out = v.iter().map(|r| {
        if r.tag == 0 || !option {
            let bytes = if r.s.ptr.is_null() || r.s.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(r.s.ptr, r.s.len as usize) }.to_vec() };
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (if r.tag == 0 { 0 } else { 1 }, bytes)
        } else {
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (1, vec![])
        }
    }).collect();
    unsafe { octo_free(l.ptr as *mut u8) };
    out
}
fn write_rows(v: &[(i64, Vec<u8>)]) -> OctoList {
    let p = unsafe { octo_alloc((v.len() * 24) as i64) } as *mut CEnumStr;
    for (i, (tag, bytes)) in v.iter().enumerate() {
        let s = if bytes.is_empty() {
            CStr { ptr: std::ptr::null_mut(), len: 0 }
        } else {
            let sp = unsafe { octo_alloc(bytes.len() as i64) };
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), sp, bytes.len()) };
            CStr { ptr: sp, len: bytes.len() as i64 }
        };
        unsafe { std::ptr::write(p.add(i), CEnumStr { tag: *tag, s }) };
    }
    OctoList { ptr: p as *mut i64, len: v.len() as i64 }
}
fn prefix_bytes(prefix: &[u8], bytes: &[u8]) -> Vec<u8> {
    let mut out = prefix.to_vec();
    out.extend_from_slice(bytes);
    out
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_count_opts(xs: OctoList) -> i64 {
    read_rows(xs, true).iter().filter(|(t, _)| *t == 0).map(|(_, b)| b.len() as i64).sum()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_tag_opts(xs: OctoList) -> OctoList {
    let rows: Vec<(i64, Vec<u8>)> = read_rows(xs, true).into_iter().map(|(t, b)| if t == 0 { (0, prefix_bytes(&b, b"!")) } else { (1, vec![]) }).collect();
    write_rows(&rows)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_make_opts() -> OctoList {
    write_rows(&[(0, b"one".to_vec()), (1, vec![]), (0, b"two".to_vec())])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_sum_res(xs: OctoList) -> i64 {
    read_rows(xs, false).iter().map(|(t, b)| if *t == 0 { b.len() as i64 } else { 100 + b.len() as i64 }).sum()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_swap_res(xs: OctoList) -> OctoList {
    let rows: Vec<(i64, Vec<u8>)> = read_rows(xs, false).into_iter().map(|(t, b)| if t == 0 { (1, prefix_bytes(&b, b"E")) } else { (0, prefix_bytes(&b, b"O")) }).collect();
    write_rows(&rows)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_echo_res(xs: OctoList) -> OctoList {
    let rows = read_rows(xs, false);
    write_rows(&rows)
}
"#,
    )
    .expect("write affine enum list bridge");
    let bridge = temp.path().join("libocto_affine_enum_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_affine_enum_lists.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_count_opts(xs: List[Option[Str]]) -> Int
    def rs_tag_opts(xs: List[Option[Str]]) -> List[Option[Str]]
    def rs_make_opts() -> List[Option[Str]]
    def rs_sum_res(xs: List[Result[Str, Str]]) -> Int
    def rs_swap_res(xs: List[Result[Str, Str]]) -> List[Result[Str, Str]]
    def rs_echo_res(xs: List[Result[Str, Str]]) -> List[Result[Str, Str]]

def show_opts(xs: List[Option[Str]]) -> Str:
    out = ""
    for i in 0..len(xs):
        match xs[i].clone():
            case Some(s):
                out += "S" + s
            case None:
                out += "N"
        out += ","
    return out

def show_res(xs: List[Result[Str, Str]]) -> Str:
    out = ""
    for i in 0..len(xs):
        match xs[i].clone():
            case Ok(s):
                out += "O" + s
            case Err(e):
                out += "E" + e
        out += ","
    return out

def main():
    xs: List[Option[Str]] = [Some("ab" + ""), None, Some("")]
    print(rs_count_opts(xs.clone()))
    t = rs_tag_opts(xs)
    print(show_opts(t))
    m = rs_make_opts()
    print(show_opts(m))
    lits: List[Option[Str]] = [Some("lit"), None]
    print(show_opts(lits.clone()))
    print(rs_count_opts(lits.clone()))
    rs: List[Result[Str, Str]] = [Ok("ok" + ""), Err("no" + "")]
    print(rs_sum_res(rs.clone()))
    sw = rs_swap_res(rs)
    print(show_res(sw))
    e = rs_echo_res([Ok("k"), Err("bad" + "!")])
    print(show_res(e))
"#,
    )
    .expect("write extern affine enum list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "2\nSab!,N,S!,\nSone,N,Stwo,\nSlit,N,\n3\n104\nEokE,OnoO,\nOk,Ebad!,\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_option_lists_of_affine_enums() {
    let temp = TempDir::new("library-option-lists-affine-enums");
    let source = temp.path().join("owned_option_lists_affine_enums.octo");
    fs::write(
        &source,
        r#"export "C" def opt_opts_len(x: Option[List[Option[Str]]]) -> Int:
    match x:
        case Some(xs):
            n = 0
            for i in 0..len(xs):
                match xs[i].clone():
                    case Some(s):
                        n += len(s)
                    case None:
                        n += 0
            return n
        case None:
            return -1

export "C" def opt_opts_echo(x: Option[List[Option[Str]]]) -> Option[List[Option[Str]]]:
    return x

export "C" def make_opt_opts() -> Option[List[Option[Str]]]:
    xs: List[Option[Str]] = [Some("ab" + ""), None]
    return Some(xs)

export "C" def opt_res_len(x: Option[List[Result[Str, Str]]]) -> Int:
    match x:
        case Some(rows):
            n = 0
            for i in 0..len(rows):
                match rows[i].clone():
                    case Ok(s):
                        n += len(s)
                    case Err(e):
                        n += 100 + len(e)
            return n
        case None:
            return -1

export "C" def opt_res_swap(x: Option[List[Result[Str, Str]]]) -> Option[List[Result[Str, Str]]]:
    match x:
        case Some(rows):
            out = rows.clone()
            for i in 0..len(out):
                match out[i].clone():
                    case Ok(s):
                        out[i] = Err("E" + s)
                    case Err(e):
                        out[i] = Ok("O" + e)
            return Some(out)
        case None:
            return None
"#,
    )
    .expect("write option-list affine-enum library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("liboptlistown.a");
    let llvm_archive = temp.path().join("liboptlistllvm.a");
    let build_owned = octo(Some("owned"))
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            owned_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_owned.status.success(),
        "owned library build failed: {}",
        stderr(&build_owned)
    );
    let build_llvm = octo(None)
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            llvm_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_llvm.status.success(),
        "llvm library build failed: {}",
        stderr(&build_llvm)
    );
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct OctoList { ptr: *mut i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CStr { ptr: *mut u8, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CEnumStr { tag: i64, s: CStr }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionList { tag: i64, value: OctoList }

unsafe extern "C" {
    fn opt_opts_len(x: COptionList) -> i64;
    fn opt_opts_echo(x: COptionList) -> COptionList;
    fn make_opt_opts() -> COptionList;
    fn opt_res_len(x: COptionList) -> i64;
    fn opt_res_swap(x: COptionList) -> COptionList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_str(s: &str) -> CStr {
    let p = unsafe { octo_alloc(s.len() as i64) };
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
    CStr { ptr: p, len: s.len() as i64 }
}
fn alloc_rows(vals: &[CEnumStr]) -> OctoList {
    let p = unsafe { octo_alloc((std::mem::size_of::<CEnumStr>() * vals.len()) as i64) } as *mut CEnumStr;
    unsafe { std::ptr::copy_nonoverlapping(vals.as_ptr(), p, vals.len()) };
    OctoList { ptr: p as *mut i64, len: vals.len() as i64 }
}
fn take_rows(l: OctoList, option: bool) -> Vec<(i64, String)> {
    let v: Vec<CEnumStr> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const CEnumStr, l.len as usize) }.to_vec() };
    let out = v.iter().map(|r| {
        if r.tag == 0 || !option {
            let bytes = if r.s.ptr.is_null() || r.s.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(r.s.ptr, r.s.len as usize) }.to_vec() };
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (if r.tag == 0 { 0 } else { 1 }, String::from_utf8(bytes).unwrap())
        } else {
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (1, String::new())
        }
    }).collect();
    unsafe { octo_free(l.ptr as *mut u8) };
    out
}
fn show(v: &[(i64, String)], option: bool) -> String {
    v.iter().map(|(t, s)| if option {
        if *t == 0 { format!("S{}", s) } else { "N".to_string() }
    } else if *t == 0 { format!("O{}", s) } else { format!("E{}", s) }).collect::<Vec<_>>().join(",")
}
fn take_opt(l: COptionList, option: bool) -> String {
    if l.tag != 0 { return "none".to_string(); }
    show(&take_rows(l.value, option), option)
}
fn main() {
    unsafe {
        let opts = alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("ab") }, CEnumStr { tag: 1, s: CStr { ptr: std::ptr::null_mut(), len: 0 } }, CEnumStr { tag: 0, s: alloc_str("") }]);
        println!("len={}", opt_opts_len(COptionList { tag: 0, value: opts }));
        let echoed = opt_opts_echo(COptionList { tag: 0, value: alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("x") }, CEnumStr { tag: 2, s: CStr { ptr: std::ptr::null_mut(), len: 0 } }]) });
        println!("echo={}", take_opt(echoed, true));
        println!("none_len={}", opt_opts_len(COptionList { tag: 1, value: OctoList { ptr: std::ptr::null_mut(), len: 0 } }));
        println!("make={}", take_opt(make_opt_opts(), true));
        let rs = alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("ok") }, CEnumStr { tag: 5, s: alloc_str("no") }]);
        println!("res_len={}", opt_res_len(COptionList { tag: 0, value: rs }));
        let sw = opt_res_swap(COptionList { tag: 0, value: alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("k") }, CEnumStr { tag: 1, s: alloc_str("bad") }]) });
        println!("swap={}", take_opt(sw, false));
        println!("res_none={}", opt_res_len(COptionList { tag: 3, value: OctoList { ptr: std::ptr::null_mut(), len: 0 } }));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=optlistown", "host-owned");
    let llvm_host = compile_host("static=optlistllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected =
        "len=2\necho=Sx,N\nnone_len=-1\nmake=Sab,N\nres_len=104\nswap=EEk,OObad\nres_none=-1\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_option_lists_of_affine_enums_match_llvm() {
    let temp = TempDir::new("extern-option-lists-affine-enums");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoList { pub ptr: *mut i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptionList { pub tag: i64, pub value: OctoList }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStr { pub ptr: *mut u8, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CEnumStr { pub tag: i64, pub s: CStr }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn read_rows(l: OctoList, option: bool) -> Vec<(i64, Vec<u8>)> {
    let v: Vec<CEnumStr> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const CEnumStr, l.len as usize) }.to_vec() };
    let out = v.iter().map(|r| {
        if r.tag == 0 || !option {
            let bytes = if r.s.ptr.is_null() || r.s.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(r.s.ptr, r.s.len as usize) }.to_vec() };
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (if r.tag == 0 { 0 } else { 1 }, bytes)
        } else {
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (1, vec![])
        }
    }).collect();
    unsafe { octo_free(l.ptr as *mut u8) };
    out
}
fn write_rows(v: &[(i64, Vec<u8>)]) -> OctoList {
    let p = unsafe { octo_alloc((v.len() * 24) as i64) } as *mut CEnumStr;
    for (i, (tag, bytes)) in v.iter().enumerate() {
        let s = if bytes.is_empty() {
            CStr { ptr: std::ptr::null_mut(), len: 0 }
        } else {
            let sp = unsafe { octo_alloc(bytes.len() as i64) };
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), sp, bytes.len()) };
            CStr { ptr: sp, len: bytes.len() as i64 }
        };
        unsafe { std::ptr::write(p.add(i), CEnumStr { tag: *tag, s }) };
    }
    OctoList { ptr: p as *mut i64, len: v.len() as i64 }
}
fn read_opt(x: COptionList, option: bool) -> Option<Vec<(i64, Vec<u8>)>> {
    if x.tag != 0 { return None; }
    Some(read_rows(x.value, option))
}
fn write_opt(v: Option<Vec<(i64, Vec<u8>)>>) -> COptionList {
    match v {
        Some(rows) => COptionList { tag: 0, value: write_rows(&rows) },
        None => COptionList { tag: 1, value: OctoList { ptr: std::ptr::null_mut(), len: 0 } },
    }
}
fn prefix(prefix: &[u8], bytes: &[u8]) -> Vec<u8> {
    let mut out = prefix.to_vec();
    out.extend_from_slice(bytes);
    out
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_opts_len(x: COptionList) -> i64 {
    match read_opt(x, true) {
        Some(rows) => rows.iter().filter(|(t, _)| *t == 0).map(|(_, b)| b.len() as i64).sum(),
        None => -1,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_opts_tag(x: COptionList) -> COptionList {
    write_opt(read_opt(x, true).map(|rows| rows.into_iter().map(|(t, b)| if t == 0 { (0, prefix(&b, b"!")) } else { (1, vec![]) }).collect()))
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_make_opt_opts() -> COptionList {
    write_opt(Some(vec![(0, b"one".to_vec()), (1, vec![]), (0, b"two".to_vec())]))
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_res_sum(x: COptionList) -> i64 {
    match read_opt(x, false) {
        Some(rows) => rows.iter().map(|(t, b)| if *t == 0 { b.len() as i64 } else { 100 + b.len() as i64 }).sum(),
        None => -1,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_res_swap(x: COptionList) -> COptionList {
    write_opt(read_opt(x, false).map(|rows| rows.into_iter().map(|(t, b)| if t == 0 { (1, prefix(&b, b"E")) } else { (0, prefix(&b, b"O")) }).collect()))
}
"#,
    )
    .expect("write option-list affine-enum bridge");
    let bridge = temp.path().join("libocto_optlist_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_option_lists_affine_enums.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt_opts_len(x: Option[List[Option[Str]]]) -> Int
    def rs_opt_opts_tag(x: Option[List[Option[Str]]]) -> Option[List[Option[Str]]]
    def rs_make_opt_opts() -> Option[List[Option[Str]]]
    def rs_opt_res_sum(x: Option[List[Result[Str, Str]]]) -> Int
    def rs_opt_res_swap(x: Option[List[Result[Str, Str]]]) -> Option[List[Result[Str, Str]]]

def show(x: Option[List[Option[Str]]]) -> Str:
    match x:
        case Some(xs):
            out = ""
            for i in 0..len(xs):
                match xs[i].clone():
                    case Some(s):
                        out += "S" + s
                    case None:
                        out += "N"
                out += ","
            return out
        case None:
            return "none"

def show_res(x: Option[List[Result[Str, Str]]]) -> Str:
    match x:
        case Some(xs):
            out = ""
            for i in 0..len(xs):
                match xs[i].clone():
                    case Ok(s):
                        out += "O" + s
                    case Err(e):
                        out += "E" + e
                out += ","
            return out
        case None:
            return "none"

def main():
    xs: List[Option[Str]] = [Some("ab" + ""), None, Some("")]
    x: Option[List[Option[Str]]] = Some(xs)
    print(rs_opt_opts_len(x.clone()))
    print(show(rs_opt_opts_tag(x)))
    print(show(rs_make_opt_opts()))
    n: Option[List[Option[Str]]] = None
    print(rs_opt_opts_len(n.clone()))
    print(show(rs_opt_opts_tag(n)))
    rs: List[Result[Str, Str]] = [Ok("ok" + ""), Err("no" + "")]
    r: Option[List[Result[Str, Str]]] = Some(rs)
    print(rs_opt_res_sum(r.clone()))
    print(show_res(rs_opt_res_swap(r)))
    rn: Option[List[Result[Str, Str]]] = None
    print(rs_opt_res_sum(rn.clone()))
    print(show_res(rs_opt_res_swap(rn)))
"#,
    )
    .expect("write extern option-list affine-enum fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "2\nSab!,N,S!,\nSone,N,Stwo,\n-1\nnone\n104\nEokE,OnoO,\n-1\nnone\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_nested_lists_of_affine_enums() {
    let temp = TempDir::new("library-nested-lists-affine-enums");
    let source = temp.path().join("owned_nested_lists_affine_enums.octo");
    fs::write(
        &source,
        r#"export "C" def nested_opts_len(xs: List[List[Option[Str]]]) -> Int:
    n = 0
    for i in 0..len(xs):
        for j in 0..len(xs[i]):
            match xs[i][j].clone():
                case Some(s):
                    n += len(s)
                case None:
                    n += 0
    return n

export "C" def nested_opts_echo(xs: List[List[Option[Str]]]) -> List[List[Option[Str]]]:
    return xs

export "C" def make_nested_opts() -> List[List[Option[Str]]]:
    return [[Some("a" + "b"), None], [Some("c" + "")]]

export "C" def nested_res_swap(xs: List[List[Result[Str, Str]]]) -> List[List[Result[Str, Str]]]:
    out = xs.clone()
    for i in 0..len(out):
        for j in 0..len(out[i]):
            match out[i][j].clone():
                case Ok(s):
                    out[i][j] = Err("E" + s)
                case Err(e):
                    out[i][j] = Ok("O" + e)
    return out

export "C" def opt_deep_len(x: Option[List[List[Option[Str]]]]) -> Int:
    match x:
        case Some(rows):
            n = 0
            for i in 0..len(rows):
                for j in 0..len(rows[i]):
                    match rows[i][j].clone():
                        case Some(s):
                            n += len(s)
                        case None:
                            n += 0
            return n
        case None:
            return -1

export "C" def make_opt_deep() -> Option[List[List[Option[Str]]]]:
    xs: List[List[Option[Str]]] = [[Some("p" + "q"), None]]
    return Some(xs)
"#,
    )
    .expect("write nested affine-enum library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libnestaown.a");
    let llvm_archive = temp.path().join("libnestallvm.a");
    let build_owned = octo(Some("owned"))
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            owned_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_owned.status.success(),
        "owned library build failed: {}",
        stderr(&build_owned)
    );
    let build_llvm = octo(None)
        .args([
            "build",
            source_str,
            "--library",
            "-o",
            llvm_archive.to_str().unwrap(),
        ])
        .output()
        .expect("octo build starts");
    assert!(
        build_llvm.status.success(),
        "llvm library build failed: {}",
        stderr(&build_llvm)
    );
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct OctoList { ptr: *mut i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CStr { ptr: *mut u8, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CEnumStr { tag: i64, s: CStr }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionList { tag: i64, value: OctoList }
unsafe extern "C" {
    fn nested_opts_len(xs: OctoList) -> i64;
    fn nested_opts_echo(xs: OctoList) -> OctoList;
    fn make_nested_opts() -> OctoList;
    fn nested_res_swap(xs: OctoList) -> OctoList;
    fn opt_deep_len(x: COptionList) -> i64;
    fn make_opt_deep() -> COptionList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_str(s: &str) -> CStr {
    let p = unsafe { octo_alloc(s.len() as i64) };
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
    CStr { ptr: p, len: s.len() as i64 }
}
fn alloc_rows(vals: &[CEnumStr]) -> OctoList {
    let p = unsafe { octo_alloc((std::mem::size_of::<CEnumStr>() * vals.len()) as i64) } as *mut CEnumStr;
    unsafe { std::ptr::copy_nonoverlapping(vals.as_ptr(), p, vals.len()) };
    OctoList { ptr: p as *mut i64, len: vals.len() as i64 }
}
fn alloc_nested(rows: &[OctoList]) -> OctoList {
    let p = unsafe { octo_alloc((std::mem::size_of::<OctoList>() * rows.len()) as i64) } as *mut OctoList;
    unsafe { std::ptr::copy_nonoverlapping(rows.as_ptr(), p, rows.len()) };
    OctoList { ptr: p as *mut i64, len: rows.len() as i64 }
}
fn take_rows(l: OctoList, option: bool) -> Vec<(i64, String)> {
    let v: Vec<CEnumStr> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const CEnumStr, l.len as usize) }.to_vec() };
    let out = v.iter().map(|r| {
        if r.tag == 0 || !option {
            let bytes = if r.s.ptr.is_null() || r.s.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(r.s.ptr, r.s.len as usize) }.to_vec() };
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (if r.tag == 0 { 0 } else { 1 }, String::from_utf8(bytes).unwrap())
        } else {
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (1, String::new())
        }
    }).collect();
    unsafe { octo_free(l.ptr as *mut u8) };
    out
}
fn take_nested(l: OctoList, option: bool) -> Vec<Vec<(i64, String)>> {
    let v: Vec<OctoList> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const OctoList, l.len as usize) }.to_vec() };
    let out = v.iter().map(|row| take_rows(*row, option)).collect();
    unsafe { octo_free(l.ptr as *mut u8) };
    out
}
fn show_row(v: &[(i64, String)], option: bool) -> String {
    v.iter().map(|(t, s)| if option {
        if *t == 0 { format!("S{}", s) } else { "N".to_string() }
    } else if *t == 0 { format!("O{}", s) } else { format!("E{}", s) }).collect::<Vec<_>>().join(",")
}
fn show_nested(v: &[Vec<(i64, String)>], option: bool) -> String {
    v.iter().map(|r| format!("[{}]", show_row(r, option))).collect::<Vec<_>>().join(";")
}
fn take_opt(l: COptionList, option: bool) -> String {
    if l.tag != 0 { return "none".to_string(); }
    show_nested(&take_nested(l.value, option), option)
}
fn main() {
    unsafe {
        let nested = alloc_nested(&[
            alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("ab") }, CEnumStr { tag: 1, s: CStr { ptr: std::ptr::null_mut(), len: 0 } }]),
            alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("") }, CEnumStr { tag: 0, s: alloc_str("z") }]),
        ]);
        println!("len={}", nested_opts_len(nested));
        let nested = alloc_nested(&[
            alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("x") }, CEnumStr { tag: 4, s: CStr { ptr: std::ptr::null_mut(), len: 0 } }]),
        ]);
        println!("echo={}", show_nested(&take_nested(nested_opts_echo(nested), true), true));
        println!("make={}", show_nested(&take_nested(make_nested_opts(), true), true));
        let rs = alloc_nested(&[
            alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("k") }, CEnumStr { tag: 1, s: alloc_str("bad") }]),
            alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("ok") }]),
        ]);
        println!("swap={}", show_nested(&take_nested(nested_res_swap(rs), false), false));
        let some = COptionList { tag: 0, value: alloc_nested(&[alloc_rows(&[CEnumStr { tag: 0, s: alloc_str("pq") }, CEnumStr { tag: 1, s: CStr { ptr: std::ptr::null_mut(), len: 0 } }])]) };
        println!("opt_len={}", opt_deep_len(some));
        let none = COptionList { tag: 2, value: OctoList { ptr: std::ptr::null_mut(), len: 0 } };
        println!("opt_none={}", opt_deep_len(none));
        println!("made={}", take_opt(make_opt_deep(), true));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=nestaown", "host-owned");
    let llvm_host = compile_host("static=nestallvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "len=3\necho=[Sx,N]\nmake=[Sab,N];[Sc]\nswap=[EEk,OObad];[EEok]\nopt_len=2\nopt_none=-1\nmade=[Spq,N]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_nested_lists_of_affine_enums_match_llvm() {
    let temp = TempDir::new("extern-nested-lists-affine-enums");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoList { pub ptr: *mut i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptionList { pub tag: i64, pub value: OctoList }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStr { pub ptr: *mut u8, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CEnumStr { pub tag: i64, pub s: CStr }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn read_rows(l: OctoList, option: bool) -> Vec<(i64, Vec<u8>)> {
    let v: Vec<CEnumStr> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const CEnumStr, l.len as usize) }.to_vec() };
    let out = v.iter().map(|r| {
        if r.tag == 0 || !option {
            let bytes = if r.s.ptr.is_null() || r.s.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(r.s.ptr, r.s.len as usize) }.to_vec() };
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (if r.tag == 0 { 0 } else { 1 }, bytes)
        } else {
            if !r.s.ptr.is_null() { unsafe { octo_free(r.s.ptr) }; }
            (1, vec![])
        }
    }).collect();
    unsafe { octo_free(l.ptr as *mut u8) };
    out
}
fn read_nested(l: OctoList, option: bool) -> Vec<Vec<(i64, Vec<u8>)>> {
    let v: Vec<OctoList> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const OctoList, l.len as usize) }.to_vec() };
    let out = v.iter().map(|row| read_rows(*row, option)).collect();
    unsafe { octo_free(l.ptr as *mut u8) };
    out
}
fn write_rows(v: &[(i64, Vec<u8>)]) -> OctoList {
    let p = unsafe { octo_alloc((v.len() * 24) as i64) } as *mut CEnumStr;
    for (i, (tag, bytes)) in v.iter().enumerate() {
        let s = if bytes.is_empty() {
            CStr { ptr: std::ptr::null_mut(), len: 0 }
        } else {
            let sp = unsafe { octo_alloc(bytes.len() as i64) };
            unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), sp, bytes.len()) };
            CStr { ptr: sp, len: bytes.len() as i64 }
        };
        unsafe { std::ptr::write(p.add(i), CEnumStr { tag: *tag, s }) };
    }
    OctoList { ptr: p as *mut i64, len: v.len() as i64 }
}
fn write_nested(v: &[Vec<(i64, Vec<u8>)>]) -> OctoList {
    let p = unsafe { octo_alloc((v.len() * 16) as i64) } as *mut OctoList;
    for (i, row) in v.iter().enumerate() {
        unsafe { std::ptr::write(p.add(i), write_rows(row)) };
    }
    OctoList { ptr: p as *mut i64, len: v.len() as i64 }
}
fn read_opt(x: COptionList, option: bool) -> Option<Vec<Vec<(i64, Vec<u8>)>>> {
    if x.tag != 0 { return None; }
    Some(read_nested(x.value, option))
}
fn write_opt(v: Option<Vec<Vec<(i64, Vec<u8>)>>>) -> COptionList {
    match v {
        Some(rows) => COptionList { tag: 0, value: write_nested(&rows) },
        None => COptionList { tag: 1, value: OctoList { ptr: std::ptr::null_mut(), len: 0 } },
    }
}
fn prefix(prefix: &[u8], bytes: &[u8]) -> Vec<u8> {
    let mut out = prefix.to_vec();
    out.extend_from_slice(bytes);
    out
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_len(xs: OctoList) -> i64 {
    read_nested(xs, true).iter().map(|row| row.iter().filter(|(t, _)| *t == 0).map(|(_, b)| b.len() as i64).sum::<i64>()).sum()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_tag(xs: OctoList) -> OctoList {
    let rows: Vec<Vec<(i64, Vec<u8>)>> = read_nested(xs, true).into_iter().map(|row| row.into_iter().map(|(t, b)| if t == 0 { (0, prefix(&b, b"!")) } else { (1, vec![]) }).collect()).collect();
    write_nested(&rows)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_make_nested() -> OctoList {
    write_nested(&[vec![(0, b"one".to_vec()), (1, vec![])], vec![(0, b"two".to_vec())]])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_res_swap(xs: OctoList) -> OctoList {
    let rows: Vec<Vec<(i64, Vec<u8>)>> = read_nested(xs, false).into_iter().map(|row| row.into_iter().map(|(t, b)| if t == 0 { (1, prefix(&b, b"E")) } else { (0, prefix(&b, b"O")) }).collect()).collect();
    write_nested(&rows)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_nested_len(x: COptionList) -> i64 {
    match read_opt(x, true) {
        Some(rows) => rows.iter().map(|row| row.iter().filter(|(t, _)| *t == 0).map(|(_, b)| b.len() as i64).sum::<i64>()).sum(),
        None => -1,
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_make_opt_nested() -> COptionList {
    write_opt(Some(vec![vec![(0, b"pq".to_vec()), (1, vec![])] ]))
}
"#,
    )
    .expect("write nested affine-enum bridge");
    let bridge = temp.path().join("libocto_nested_affine_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_nested_lists_affine_enums.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_nested_len(xs: List[List[Option[Str]]]) -> Int
    def rs_nested_tag(xs: List[List[Option[Str]]]) -> List[List[Option[Str]]]
    def rs_make_nested() -> List[List[Option[Str]]]
    def rs_nested_res_swap(xs: List[List[Result[Str, Str]]]) -> List[List[Result[Str, Str]]]
    def rs_opt_nested_len(x: Option[List[List[Option[Str]]]]) -> Int
    def rs_make_opt_nested() -> Option[List[List[Option[Str]]]]

def show(xs: List[List[Option[Str]]]) -> Str:
    out = ""
    for i in 0..len(xs):
        out += "["
        for j in 0..len(xs[i]):
            match xs[i][j].clone():
                case Some(s):
                    out += "S" + s
                case None:
                    out += "N"
        out += "];"
    return out

def show_res(xs: List[List[Result[Str, Str]]]) -> Str:
    out = ""
    for i in 0..len(xs):
        out += "["
        for j in 0..len(xs[i]):
            match xs[i][j].clone():
                case Ok(s):
                    out += "O" + s
                case Err(e):
                    out += "E" + e
        out += "];"
    return out

def show_opt(x: Option[List[List[Option[Str]]]]) -> Str:
    match x:
        case Some(xs):
            return show(xs)
        case None:
            return "none"

def main():
    xs: List[List[Option[Str]]] = [[Some("ab" + ""), None], [Some("")]]
    print(rs_nested_len(xs.clone()))
    print(show(rs_nested_tag(xs)))
    print(show(rs_make_nested()))
    lits: List[List[Option[Str]]] = [[Some("lit"), None]]
    print(show(lits.clone()))
    print(rs_nested_len(lits))
    rs: List[List[Result[Str, Str]]] = [[Ok("k" + ""), Err("bad" + "!")]]
    print(show_res(rs_nested_res_swap(rs)))
    x: Option[List[List[Option[Str]]]] = Some([[Some("p" + "q"), None]])
    print(rs_opt_nested_len(x.clone()))
    print(show_opt(rs_make_opt_nested()))
    n: Option[List[List[Option[Str]]]] = None
    print(rs_opt_nested_len(n))
"#,
    )
    .expect("write extern nested affine-enum fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "2\n[Sab!N];[S!];\n[SoneN];[Stwo];\n[SlitN];\n3\n[EkEObad!O];\n2\n[SpqN];\n-1\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_option_list_elements() {
    let temp = TempDir::new("library-option-list-elements");
    let source = temp.path().join("owned_option_list_elements.octo");
    fs::write(
        &source,
        r#"export "C" def opt_rows_len(xs: List[Option[List[Int]]]) -> Int:
    n = 0
    for i in 0..len(xs):
        match xs[i].clone():
            case Some(row):
                n += len(row)
            case None:
                n += 0
    return n

export "C" def opt_rows_echo(xs: List[Option[List[Int]]]) -> List[Option[List[Int]]]:
    return xs

export "C" def make_opt_rows() -> List[Option[List[Int]]]:
    rows: List[Option[List[Int]]] = [Some([1 + 1, 3]), None]
    return rows

export "C" def make_opt_str_rows() -> List[Option[List[Str]]]:
    rows: List[Option[List[Str]]] = [Some(["a" + "b", "c"]), None, Some([""])]
    return rows
"#,
    )
    .expect("write option-list element library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("liboptelemown.a");
    let llvm_archive = temp.path().join("liboptelemlvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct OctoList { ptr: *mut i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionList { tag: i64, value: OctoList }
#[repr(C)]
#[derive(Clone, Copy)]
struct CStr { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn opt_rows_len(xs: OctoList) -> i64;
    fn opt_rows_echo(xs: OctoList) -> OctoList;
    fn make_opt_rows() -> OctoList;
    fn make_opt_str_rows() -> OctoList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_ints(vals: &[i64]) -> OctoList {
    let p = unsafe { octo_alloc((vals.len() * 8) as i64) } as *mut i64;
    unsafe { std::ptr::copy_nonoverlapping(vals.as_ptr(), p, vals.len()) };
    OctoList { ptr: p, len: vals.len() as i64 }
}
fn alloc_rows(rows: &[Option<&[i64]>]) -> OctoList {
    let p = unsafe { octo_alloc((rows.len() * 24) as i64) } as *mut COptionList;
    for (i, row) in rows.iter().enumerate() {
        let row = match row {
            Some(vals) => COptionList { tag: 0, value: alloc_ints(vals) },
            None => COptionList { tag: 2, value: OctoList { ptr: std::ptr::null_mut(), len: 0 } },
        };
        unsafe { std::ptr::write(p.add(i), row) };
    }
    OctoList { ptr: p as *mut i64, len: rows.len() as i64 }
}
fn read_int_rows(l: OctoList) -> Vec<Option<Vec<i64>>> {
    let v: Vec<COptionList> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const COptionList, l.len as usize) }.to_vec() };
    let out = v.iter().map(|r| {
        if r.tag != 0 { return None; }
        let vals: Vec<i64> = if r.value.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(r.value.ptr as *const i64, r.value.len as usize) }.to_vec() };
        if !r.value.ptr.is_null() { unsafe { octo_free(r.value.ptr as *mut u8) }; }
        Some(vals)
    }).collect();
    if !l.ptr.is_null() { unsafe { octo_free(l.ptr as *mut u8) }; }
    out
}
fn read_str_rows(l: OctoList) -> Vec<Option<Vec<String>>> {
    let v: Vec<COptionList> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const COptionList, l.len as usize) }.to_vec() };
    let out = v.iter().map(|r| {
        if r.tag != 0 { return None; }
        let ss: Vec<CStr> = if r.value.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(r.value.ptr as *const CStr, r.value.len as usize) }.to_vec() };
        let mut texts = Vec::new();
        for s in ss {
            let bytes = if s.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(s.ptr, s.len as usize) }.to_vec() };
            if !s.ptr.is_null() { unsafe { octo_free(s.ptr) }; }
            texts.push(String::from_utf8(bytes).unwrap());
        }
        if !r.value.ptr.is_null() { unsafe { octo_free(r.value.ptr as *mut u8) }; }
        Some(texts)
    }).collect();
    if !l.ptr.is_null() { unsafe { octo_free(l.ptr as *mut u8) }; }
    out
}
fn show_ints(rows: &[Option<Vec<i64>>]) -> String {
    rows.iter().map(|r| match r {
        Some(v) => format!("[{}]", v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")),
        None => "N".to_string(),
    }).collect::<Vec<_>>().join(";")
}
fn show_strs(rows: &[Option<Vec<String>>]) -> String {
    rows.iter().map(|r| match r {
        Some(v) => format!("[{}]", v.join(",")),
        None => "N".to_string(),
    }).collect::<Vec<_>>().join(";")
}
fn main() {
    unsafe {
        let input = alloc_rows(&[Some(&[1, 2, 3]), None, Some(&[])]);
        println!("len={}", opt_rows_len(input));
        let echoed = opt_rows_echo(alloc_rows(&[Some(&[4]), None, Some(&[5, 6])]));
        println!("echo={}", show_ints(&read_int_rows(echoed)));
        println!("make_int={}", show_ints(&read_int_rows(make_opt_rows())));
        println!("make_str={}", show_strs(&read_str_rows(make_opt_str_rows())));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write option-list element host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=optelemown", "host-owned");
    let llvm_host = compile_host("static=optelemlvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "len=3\necho=[4];N;[5,6]\nmake_int=[2,3];N\nmake_str=[ab,c];N;[]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_option_list_elements_match_llvm() {
    let temp = TempDir::new("extern-option-list-elements");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoList { pub ptr: *mut i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptionList { pub tag: i64, pub value: OctoList }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStr { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn alloc_ints(vals: &[i64]) -> OctoList {
    let p = unsafe { octo_alloc((vals.len() * 8) as i64) } as *mut i64;
    unsafe { std::ptr::copy_nonoverlapping(vals.as_ptr(), p, vals.len()) };
    OctoList { ptr: p, len: vals.len() as i64 }
}
fn alloc_str(s: &str) -> CStr {
    let bytes = s.as_bytes();
    let p = unsafe { octo_alloc(bytes.len().max(1) as i64) };
    if !bytes.is_empty() { unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len()) }; }
    CStr { ptr: p, len: bytes.len() as i64 }
}
fn alloc_rows(rows: &[Option<&[i64]>]) -> OctoList {
    let p = unsafe { octo_alloc((rows.len() * 24) as i64) } as *mut COptionList;
    for (i, row) in rows.iter().enumerate() {
        let row = match row {
            Some(vals) => COptionList { tag: 0, value: alloc_ints(vals) },
            None => COptionList { tag: 1, value: OctoList { ptr: std::ptr::null_mut(), len: 0 } },
        };
        unsafe { std::ptr::write(p.add(i), row) };
    }
    OctoList { ptr: p as *mut i64, len: rows.len() as i64 }
}
fn read_rows(l: OctoList) -> Vec<Option<Vec<i64>>> {
    let v: Vec<COptionList> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const COptionList, l.len as usize) }.to_vec() };
    let out = v.iter().map(|r| {
        if r.tag != 0 { return None; }
        let vals: Vec<i64> = if r.value.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(r.value.ptr as *const i64, r.value.len as usize) }.to_vec() };
        if !r.value.ptr.is_null() { unsafe { octo_free(r.value.ptr as *mut u8) }; }
        Some(vals)
    }).collect();
    if !l.ptr.is_null() { unsafe { octo_free(l.ptr as *mut u8) }; }
    out
}
fn read_str_rows(l: OctoList) -> Vec<Option<Vec<Vec<u8>>>> {
    let v: Vec<COptionList> = if l.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(l.ptr as *const COptionList, l.len as usize) }.to_vec() };
    let out = v.iter().map(|r| {
        if r.tag != 0 { return None; }
        let ss: Vec<CStr> = if r.value.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(r.value.ptr as *const CStr, r.value.len as usize) }.to_vec() };
        let mut texts = Vec::new();
        for s in ss {
            let bytes = if s.len == 0 { vec![] } else { unsafe { std::slice::from_raw_parts(s.ptr, s.len as usize) }.to_vec() };
            if !s.ptr.is_null() { unsafe { octo_free(s.ptr) }; }
            texts.push(bytes);
        }
        if !r.value.ptr.is_null() { unsafe { octo_free(r.value.ptr as *mut u8) }; }
        Some(texts)
    }).collect();
    if !l.ptr.is_null() { unsafe { octo_free(l.ptr as *mut u8) }; }
    out
}
fn alloc_str_rows(rows: &[Option<&[&str]>]) -> OctoList {
    let p = unsafe { octo_alloc((rows.len() * 24) as i64) } as *mut COptionList;
    for (i, row) in rows.iter().enumerate() {
        let row = match row {
            Some(ss) => {
                let arr = unsafe { octo_alloc((ss.len() * 16) as i64) } as *mut CStr;
                for (j, s) in ss.iter().enumerate() { unsafe { std::ptr::write(arr.add(j), alloc_str(s)) }; }
                COptionList { tag: 0, value: OctoList { ptr: arr as *mut i64, len: ss.len() as i64 } }
            }
            None => COptionList { tag: 3, value: OctoList { ptr: std::ptr::null_mut(), len: 0 } },
        };
        unsafe { std::ptr::write(p.add(i), row) };
    }
    OctoList { ptr: p as *mut i64, len: rows.len() as i64 }
}
fn prefix(mut bytes: Vec<u8>, p: &[u8]) -> Vec<u8> { bytes.extend_from_slice(p); bytes }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows_len(xs: OctoList) -> i64 {
    read_rows(xs).iter().flatten().map(|v| v.iter().sum::<i64>()).sum()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows_echo(xs: OctoList) -> OctoList {
    let rows: Vec<Option<Vec<i64>>> = read_rows(xs).into_iter().map(|r| r.map(|v| v.into_iter().map(|x| x + 1).collect())).collect();
    let refs: Vec<Option<&[i64]>> = rows.iter().map(|r| r.as_deref()).collect();
    alloc_rows(&refs)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows_make() -> OctoList {
    alloc_rows(&[Some(&[7, 8]), None])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_str_rows_tag(xs: OctoList) -> OctoList {
    let rows = read_str_rows(xs);
    let text: Vec<Option<Vec<String>>> = rows.into_iter().map(|r| r.map(|v| v.into_iter().map(|b| String::from_utf8(prefix(b, b"!")).unwrap()).collect())).collect();
    let refs: Vec<Option<Vec<&str>>> = text.iter().map(|r| r.as_ref().map(|v| v.iter().map(|s| s.as_str()).collect())).collect();
    let slice: Vec<Option<&[&str]>> = refs.iter().map(|r| r.as_deref()).collect();
    alloc_str_rows(&slice)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_str_rows_make() -> OctoList {
    alloc_str_rows(&[Some(&["a", "bc"]), None])
}
"#,
    )
    .expect("write option-list element bridge");
    let bridge = temp.path().join("libocto_option_list_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_option_list_elements.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt_rows_len(xs: List[Option[List[Int]]]) -> Int
    def rs_opt_rows_echo(xs: List[Option[List[Int]]]) -> List[Option[List[Int]]]
    def rs_opt_rows_make() -> List[Option[List[Int]]]
    def rs_opt_str_rows_tag(xs: List[Option[List[Str]]]) -> List[Option[List[Str]]]
    def rs_opt_str_rows_make() -> List[Option[List[Str]]]

def total(xs: List[Option[List[Int]]]) -> Int:
    n = 0
    for i in 0..len(xs):
        match xs[i].clone():
            case Some(row):
                for j in 0..len(row):
                    n += row[j]
            case None:
                n += 0
    return n

def shape(xs: List[Option[List[Int]]]) -> Str:
    out = ""
    for i in 0..len(xs):
        match xs[i].clone():
            case Some(row):
                out += "["
                for j in 0..len(row):
                    out += "x"
                out += "]"
            case None:
                out += "N"
        if i + 1 < len(xs):
            out += ";"
    return out

def show_str(xs: List[Option[List[Str]]]) -> Str:
    out = ""
    for i in 0..len(xs):
        match xs[i].clone():
            case Some(row):
                out += "["
                for j in 0..len(row):
                    out += row[j].clone()
                    if j + 1 < len(row):
                        out += ","
                out += "]"
            case None:
                out += "N"
        if i + 1 < len(xs):
            out += ";"
    return out

def main():
    xs: List[Option[List[Int]]] = [Some([1, 2]), None, Some([3])]
    print(rs_opt_rows_len(xs.clone()))
    echoed = rs_opt_rows_echo(xs)
    print(shape(echoed.clone()))
    print(total(echoed))
    made = rs_opt_rows_make()
    print(shape(made.clone()))
    print(total(made))
    ss: List[Option[List[Str]]] = [Some(["a" + "", "b"]), None]
    print(show_str(ss.clone()))
    print(show_str(rs_opt_str_rows_tag(ss)))
    print(show_str(rs_opt_str_rows_make()))
"#,
    )
    .expect("write extern option-list element fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "6\n[xx];N;[x]\n9\n[xx];N\n15\n[a,b];N\n[a!,b!];N\n[a,bc];N\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_nested_scalar_options() {
    let temp = TempDir::new("library-nested-scalar-options");
    let source = temp.path().join("owned_nested_options.octo");
    fs::write(
        &source,
        r#"export "C" def opt2_echo(x: Option[Option[Int]]) -> Option[Option[Int]]:
    return x

export "C" def opt2_bool(x: Option[Option[Bool]]) -> Option[Option[Bool]]:
    return x

export "C" def opt2_make(kind: Int, v: Int) -> Option[Option[Int]]:
    if kind == 2:
        return Some(Some(v))
    if kind == 1:
        return Some(None)
    return None
"#,
    )
    .expect("write nested option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libopt2own.a");
    let llvm_archive = temp.path().join("libopt2llvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct COption { tag: i64, payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionOption { tag: i64, inner: COption }
unsafe extern "C" {
    fn opt2_echo(x: COptionOption) -> COptionOption;
    fn opt2_bool(x: COptionOption) -> COptionOption;
    fn opt2_make(kind: i64, v: i64) -> COptionOption;
    fn octo_runtime_finish();
}
fn show(o: COptionOption) -> String {
    if o.tag != 0 { return format!("N({},{})", o.inner.tag, o.inner.payload); }
    if o.inner.tag != 0 { return format!("S(N)({},{})", o.inner.tag, o.inner.payload); }
    format!("S(S({}))", o.inner.payload)
}
fn main() {
    unsafe {
        let values = [
            COptionOption { tag: 0, inner: COption { tag: 0, payload: 5 } },
            COptionOption { tag: 0, inner: COption { tag: 1, payload: 7 } },
            COptionOption { tag: 3, inner: COption { tag: 9, payload: 11 } },
            COptionOption { tag: 0, inner: COption { tag: 2, payload: 13 } },
            COptionOption { tag: 0, inner: COption { tag: 0, payload: 2 } },
        ];
        for value in values {
            let echoed = opt2_echo(value);
            println!("{} -> {}", show(value), show(echoed));
            let flag = opt2_bool(value);
            println!("b {} {} {}", flag.tag, flag.inner.tag, flag.inner.payload);
        }
        for kind in 0..3 {
            let made = opt2_make(kind, 42);
            println!("m {} {} {}", made.tag, made.inner.tag, made.inner.payload);
        }
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write nested option host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=opt2own", "host-owned");
    let llvm_host = compile_host("static=opt2llvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "S(S(5)) -> S(S(5))\nb 0 0 1\nS(N)(1,7) -> S(N)(1,0)\nb 0 1 0\nN(9,11) -> N(0,0)\nb 1 0 0\nS(N)(2,13) -> S(N)(1,0)\nb 0 1 0\nS(S(2)) -> S(S(2))\nb 0 0 1\nm 1 0 0\nm 0 1 0\nm 0 0 42\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_nested_scalar_options_match_llvm() {
    let temp = TempDir::new("extern-nested-scalar-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption { pub tag: i64, pub payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptionOption { pub tag: i64, pub inner: COption }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt2_echo(x: COptionOption) -> COptionOption {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt2_bool(x: COptionOption) -> COptionOption {
    COptionOption {
        tag: x.tag,
        inner: COption {
            tag: x.inner.tag,
            payload: if x.inner.payload & 1 != 0 { 1 } else { 0 },
        },
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt2_raw(v: i64) -> COptionOption {
    COptionOption { tag: 0, inner: COption { tag: 0, payload: v } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt2_make(kind: i64, v: i64) -> COptionOption {
    match kind {
        2 => COptionOption { tag: 0, inner: COption { tag: 0, payload: v } },
        1 => COptionOption { tag: 0, inner: COption { tag: 1, payload: 0 } },
        _ => COptionOption { tag: 1, inner: COption { tag: 0, payload: 0 } },
    }
}
"#,
    )
    .expect("write nested option bridge");
    let bridge = temp.path().join("libocto_nested_option_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_nested_options.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt2_echo(x: Option[Option[Int]]) -> Option[Option[Int]]
    def rs_opt2_bool(x: Option[Option[Bool]]) -> Option[Option[Bool]]
    def rs_opt2_raw(v: Int) -> Option[Option[Bool]]
    def rs_opt2_make(kind: Int, v: Int) -> Option[Option[Int]]

def show(v: Option[Option[Int]]):
    match v:
        case Some(inner):
            match inner:
                case Some(x):
                    print(100 + x)
                case None:
                    print(1)
        case None:
            print(0)

def showb(v: Option[Option[Bool]]):
    match v:
        case Some(inner):
            match inner:
                case Some(x):
                    if x:
                        print(12)
                    else:
                        print(10)
                case None:
                    print(1)
        case None:
            print(0)

def main():
    for kind in 0..3:
        v = rs_opt2_make(kind, 42)
        show(v)
        show(rs_opt2_echo(v))
    showb(rs_opt2_bool(Some(Some(True))))
    showb(rs_opt2_bool(Some(None)))
    showb(rs_opt2_bool(None))
    showb(rs_opt2_raw(2))
    showb(rs_opt2_raw(4))
"#,
    )
    .expect("write extern nested scalar option fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "0\n0\n1\n1\n142\n142\n12\n1\n0\n12\n12\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_nested_scalar_option_lists() {
    let temp = TempDir::new("library-nested-scalar-option-lists");
    let source = temp.path().join("owned_nested_option_lists.octo");
    fs::write(
        &source,
        r#"export "C" def echo_opt2_rows(xs: List[Option[Option[Int]]]) -> List[Option[Option[Int]]]:
    return xs

export "C" def echo_opt2_flags(xs: List[Option[Option[Bool]]]) -> List[Option[Option[Bool]]]:
    return xs

export "C" def make_opt2_rows() -> List[Option[Option[Int]]]:
    rows: List[Option[Option[Int]]] = [Some(Some(5)), Some(None), None]
    return rows
"#,
    )
    .expect("write nested option list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libopt2rowsown.a");
    let llvm_archive = temp.path().join("libopt2rowsllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct COption { tag: i64, payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionOption { tag: i64, inner: COption }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut COptionOption, len: i64 }
unsafe extern "C" {
    fn echo_opt2_rows(xs: CList) -> CList;
    fn echo_opt2_flags(xs: CList) -> CList;
    fn make_opt2_rows() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn wrap(tag: i64, inner: i64, payload: i64) -> COptionOption {
    COptionOption { tag, inner: COption { tag: inner, payload } }
}
fn alloc_rows(rows: &[[i64; 3]]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) } as *mut COptionOption;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(wrap(row[0], row[1], row[2])) };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn take(list: CList) -> String {
    let values: Vec<COptionOption> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    values
        .iter()
        .map(|row| format!("[{},{},{}]", row.tag, row.inner.tag, row.inner.payload))
        .collect::<Vec<_>>()
        .join(";")
}
fn main() {
    unsafe {
        let ints = take(echo_opt2_rows(alloc_rows(&[
            [0, 0, 55],
            [0, 1, 7],
            [5, 9, 11],
            [0, 4, 17],
            [3, 0, 13],
        ])));
        println!("ints={ints}");
        let flags = take(echo_opt2_flags(alloc_rows(&[
            [0, 0, 5],
            [0, 1, 7],
            [4, 9, 11],
            [0, 2, 13],
            [0, 0, 0],
            [0, 0, 2],
            [0, 0, 4],
        ])));
        println!("flags={flags}");
        let made = take(make_opt2_rows());
        println!("made={made}");
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write nested option list host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=opt2rowsown", "host-owned");
    let llvm_host = compile_host("static=opt2rowsllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "ints=[0,0,55];[0,1,0];[1,0,0];[0,1,0];[1,0,0]\nflags=[0,0,1];[0,1,0];[1,0,0];[0,1,0];[0,0,0];[0,0,1];[0,0,1]\nmade=[0,0,5];[0,1,0];[1,0,0]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_nested_scalar_option_lists_match_llvm() {
    let temp = TempDir::new("extern-nested-scalar-option-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption { pub tag: i64, pub payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptionOption { pub tag: i64, pub inner: COption }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoList { pub ptr: *mut COptionOption, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn alloc_rows(rows: &[[i64; 3]]) -> OctoList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) } as *mut COptionOption;
    for (index, row) in rows.iter().enumerate() {
        let value = COptionOption {
            tag: row[0],
            inner: COption { tag: row[1], payload: row[2] },
        };
        unsafe { ptr.add(index).write(value) };
    }
    OctoList { ptr, len: rows.len() as i64 }
}
fn read_rows(list: OctoList) -> Vec<COptionOption> {
    let values = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    values
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt2_rows_echo(xs: OctoList) -> OctoList {
    let rows = read_rows(xs);
    let out: Vec<[i64; 3]> = rows
        .iter()
        .map(|row| {
            if row.tag != 0 {
                [3, 9, 11]
            } else if row.inner.tag != 0 {
                [0, 4, 7]
            } else {
                [0, 0, row.inner.payload + 1]
            }
        })
        .collect();
    alloc_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt2_flags_echo(xs: OctoList) -> OctoList {
    let rows = read_rows(xs);
    let out: Vec<[i64; 3]> = rows
        .iter()
        .map(|row| {
            if row.tag != 0 {
                [2, 8, 9]
            } else if row.inner.tag != 0 {
                [0, 6, 9]
            } else if row.inner.payload != 0 {
                [0, 0, 5]
            } else {
                [0, 0, 0]
            }
        })
        .collect();
    alloc_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt2_rows_make() -> OctoList {
    alloc_rows(&[[0, 0, 42], [0, 9, 7], [4, 8, 9]])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt2_flags_raw() -> OctoList {
    alloc_rows(&[[0, 0, 2], [0, 0, 4], [0, 0, 0], [0, 1, 3]])
}
"#,
    )
    .expect("write nested option list bridge");
    let bridge = temp.path().join("libocto_nested_option_list_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_nested_option_lists.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt2_rows_echo(xs: List[Option[Option[Int]]]) -> List[Option[Option[Int]]]
    def rs_opt2_flags_echo(xs: List[Option[Option[Bool]]]) -> List[Option[Option[Bool]]]
    def rs_opt2_rows_make() -> List[Option[Option[Int]]]
    def rs_opt2_flags_raw() -> List[Option[Option[Bool]]]

def dump_int_rows(xs: List[Option[Option[Int]]]):
    for i in 0..len(xs):
        match xs[i].clone():
            case Some(inner):
                print(0)
                match inner:
                    case Some(v):
                        print(0)
                        print(v)
                    case None:
                        print(1)
                        print(0)
            case None:
                print(1)
                print(0)
                print(0)

def dump_flag_rows(xs: List[Option[Option[Bool]]]):
    for i in 0..len(xs):
        match xs[i].clone():
            case Some(inner):
                print(0)
                match inner:
                    case Some(v):
                        print(0)
                        if v:
                            print(1)
                        else:
                            print(0)
                    case None:
                        print(1)
                        print(0)
            case None:
                print(1)
                print(0)
                print(0)

def main():
    xs: List[Option[Option[Int]]] = [Some(Some(1)), Some(None), None]
    ys: List[Option[Option[Int]]] = rs_opt2_rows_echo(xs)
    print(len(ys))
    dump_int_rows(ys)
    flags: List[Option[Option[Bool]]] = [Some(Some(True)), None]
    echoed: List[Option[Option[Bool]]] = rs_opt2_flags_echo(flags)
    print(len(echoed))
    dump_flag_rows(echoed)
    made: List[Option[Option[Int]]] = rs_opt2_rows_make()
    print(len(made))
    dump_int_rows(made)
    raw_flags: List[Option[Option[Bool]]] = rs_opt2_flags_raw()
    print(len(raw_flags))
    dump_flag_rows(raw_flags)
"#,
    )
    .expect("write extern nested option list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "3\n0\n0\n2\n0\n1\n0\n1\n0\n0\n2\n0\n0\n1\n1\n0\n0\n3\n0\n0\n42\n0\n1\n0\n1\n0\n0\n4\n0\n0\n1\n0\n0\n1\n0\n0\n0\n0\n1\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_user_enum_lists() {
    let temp = TempDir::new("library-scalar-user-enum-lists");
    let source = temp.path().join("owned_scalar_user_enums.octo");
    fs::write(
        &source,
        r#"enum Shape:
    Dot
    Circle(Int)
    Flag(Bool)

enum Unit:
    A
    B

export "C" def echo_shapes(xs: List[Shape]) -> List[Shape]:
    return xs

export "C" def make_shapes() -> List[Shape]:
    return [Shape.Flag(True), Shape.Circle(7), Shape.Dot, Shape.Flag(False)]

export "C" def sum_shapes(xs: List[Shape]) -> Int:
    total = 0
    for i in 0..len(xs):
        match xs[i]:
            case Shape.Dot:
                total += 100
            case Shape.Circle(v):
                total += v
            case Shape.Flag(b):
                if b:
                    total += 1000
                else:
                    total += 10
    return total

export "C" def echo_units(xs: List[Unit]) -> List[Unit]:
    return xs

export "C" def make_units() -> List[Unit]:
    return [Unit.B, Unit.A, Unit.B]

export "C" def echo_deep(xs: List[List[Shape]]) -> List[List[Shape]]:
    return xs

export "C" def make_deep() -> List[List[Shape]]:
    return [[Shape.Circle(2)], [Shape.Flag(True), Shape.Dot]]

export "C" def opt_shapes(x: Option[List[Shape]]) -> Option[List[Shape]]:
    return x
"#,
    )
    .expect("write scalar user enum list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libuserenumown.a");
    let llvm_archive = temp.path().join("libuserenumllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CEnum { tag: i64, payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut CEnum, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CNestedList { ptr: *mut CList, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionList { tag: i64, value: CList }
unsafe extern "C" {
    fn echo_shapes(xs: CList) -> CList;
    fn make_shapes() -> CList;
    fn sum_shapes(xs: CList) -> i64;
    fn echo_units(xs: CList) -> CList;
    fn make_units() -> CList;
    fn echo_deep(xs: CNestedList) -> CNestedList;
    fn make_deep() -> CNestedList;
    fn opt_shapes(x: COptionList) -> COptionList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_rows(rows: &[(i64, i64)]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 16) as i64) } as *mut CEnum;
    for (index, (tag, payload)) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(CEnum { tag: *tag, payload: *payload }) };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn take_rows(list: CList) -> Vec<(i64, i64)> {
    let values: Vec<(i64, i64)> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }
            .iter()
            .map(|row| (row.tag, row.payload))
            .collect()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    values
}
fn show(rows: &[(i64, i64)]) -> String {
    rows.iter()
        .map(|(tag, payload)| format!("[{tag},{payload}]"))
        .collect::<Vec<_>>()
        .join(";")
}
fn show_deep(list: CNestedList) -> String {
    let outer: Vec<CList> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    outer
        .iter()
        .map(|inner| format!("{}:{}", inner.len, show(&take_rows(*inner))))
        .collect::<Vec<_>>()
        .join("|")
}
fn main() {
    unsafe {
        let echoed = take_rows(echo_shapes(alloc_rows(&[
            (0, 0),
            (1, 3),
            (2, 2),
            (7, 0),
        ])));
        println!("echo={}", show(&echoed));
        let made = take_rows(make_shapes());
        println!("made={}", show(&made));
        println!(
            "sum={}",
            sum_shapes(alloc_rows(&[(0, 0), (1, 5), (2, 5), (9, 0)]))
        );
        let units = take_rows(echo_units(alloc_rows(&[(0, 9), (1, 0), (5, 7)])));
        println!("units={}", show(&units));
        let made_units = take_rows(make_units());
        println!("made_units={}", show(&made_units));
        let deep = make_deep();
        println!("deep={}", show_deep(deep));
        let deep_copy = echo_deep(make_deep());
        println!("echo_deep={}", show_deep(deep_copy));
        let some_rows = alloc_rows(&[(2, 9), (0, 0)]);
        let some = opt_shapes(COptionList {
            tag: 0,
            value: some_rows,
        });
        let some_list = take_rows(some.value);
        println!("opt={}:{}", some.tag, show(&some_list));
        let none = opt_shapes(COptionList {
            tag: 1,
            value: CList {
                ptr: std::ptr::null_mut(),
                len: 0,
            },
        });
        println!("opt_none={}:{}", none.tag, none.value.len);
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar user enum list host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=userenumown", "host-owned");
    let llvm_host = compile_host("static=userenumllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo=[0,0];[1,3];[2,1];[2,0]\nmade=[2,1];[1,7];[0,0];[2,0]\nsum=1115\nunits=[0,0];[1,0];[1,0]\nmade_units=[1,0];[0,0];[1,0]\ndeep=1:[1,2]|2:[2,1];[0,0]\necho_deep=1:[1,2]|2:[2,1];[0,0]\nopt=0:[2,1];[0,0]\nopt_none=1:0\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_user_enum_lists_match_llvm() {
    let temp = TempDir::new("extern-scalar-user-enum-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CEnum { pub tag: i64, pub payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut CEnum, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn read_rows(list: CList) -> Vec<CEnum> {
    let values = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    values
}
fn write_rows(rows: &[CEnum]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 16) as i64) } as *mut CEnum;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_shapes_echo(xs: CList) -> CList {
    let out: Vec<CEnum> = read_rows(xs)
        .into_iter()
        .map(|row| match row.tag {
            0 => CEnum { tag: 1, payload: 10 },
            1 => CEnum {
                tag: 2,
                payload: if row.payload != 0 { 1 } else { 0 },
            },
            _ => CEnum { tag: 0, payload: 0 },
        })
        .collect();
    write_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_shapes_make() -> CList {
    write_rows(&[
        CEnum { tag: 0, payload: 42 },
        CEnum { tag: 1, payload: 3 },
        CEnum { tag: 2, payload: 4 },
        CEnum { tag: 9, payload: 5 },
    ])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_units_make() -> CList {
    write_rows(&[
        CEnum { tag: 0, payload: 77 },
        CEnum { tag: 1, payload: 88 },
        CEnum { tag: 5, payload: 99 },
    ])
}
"#,
    )
    .expect("write scalar user enum list bridge");
    let bridge = temp.path().join("libocto_user_enum_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_user_enums.octo");
    fs::write(
        &source,
        r#"enum Shape:
    Dot
    Circle(Int)
    Flag(Bool)

enum Unit:
    A
    B

extern "C":
    def rs_shapes_echo(xs: List[Shape]) -> List[Shape]
    def rs_shapes_make() -> List[Shape]
    def rs_units_make() -> List[Unit]

def show_shapes(xs: List[Shape]):
    print(len(xs))
    for i in 0..len(xs):
        match xs[i]:
            case Shape.Dot:
                print(100)
            case Shape.Circle(v):
                print(v)
            case Shape.Flag(b):
                if b:
                    print(1)
                else:
                    print(0)

def show_units(xs: List[Unit]):
    print(len(xs))
    for i in 0..len(xs):
        match xs[i]:
            case Unit.A:
                print(1)
            case Unit.B:
                print(2)

def main():
    xs: List[Shape] = [Shape.Dot, Shape.Circle(3), Shape.Flag(True), Shape.Flag(False)]
    ys: List[Shape] = rs_shapes_echo(xs)
    show_shapes(ys)
    made: List[Shape] = rs_shapes_make()
    show_shapes(made)
    units: List[Unit] = rs_units_make()
    show_units(units)
"#,
    )
    .expect("write extern scalar user enum list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "4\n10\n1\n100\n100\n4\n100\n3\n1\n1\n3\n1\n2\n2\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_user_enums() {
    let temp = TempDir::new("library-scalar-user-enums");
    let source = temp.path().join("owned_scalar_user_enum_values.octo");
    fs::write(
        &source,
        r#"enum Shape:
    Dot
    Circle(Int)
    Flag(Bool)

enum Unit:
    A
    B

export "C" def echo_shape(x: Shape) -> Shape:
    return x

export "C" def next_shape(x: Shape) -> Shape:
    match x:
        case Shape.Dot:
            return Shape.Circle(1)
        case Shape.Circle(v):
            return Shape.Flag(v > 0)
        case Shape.Flag(b):
            if b:
                return Shape.Circle(10)
            return Shape.Dot

export "C" def echo_unit(x: Unit) -> Unit:
    return x

export "C" def describe_shape(x: Shape) -> Int:
    match x:
        case Shape.Dot:
            return 7
        case Shape.Circle(v):
            return v
        case Shape.Flag(b):
            if b:
                return 100
            return 10
"#,
    )
    .expect("write scalar user enum value library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libuservalown.a");
    let llvm_archive = temp.path().join("libuservalllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CEnum { tag: i64, payload: i64 }
unsafe extern "C" {
    fn echo_shape(x: CEnum) -> CEnum;
    fn next_shape(x: CEnum) -> CEnum;
    fn echo_unit(x: CEnum) -> CEnum;
    fn describe_shape(x: CEnum) -> i64;
    fn octo_runtime_finish();
}
fn show(value: CEnum) -> String {
    format!("[{},{}]", value.tag, value.payload)
}
fn main() {
    unsafe {
        for (tag, payload) in [(0, 0), (1, 5), (2, 1), (2, 0), (2, 7)] {
            let input = CEnum { tag, payload };
            println!(
                "in={} echo={} next={} desc={}",
                show(input),
                show(echo_shape(input)),
                show(next_shape(input)),
                describe_shape(input)
            );
        }
        for (tag, payload) in [(0, 0), (1, 0), (5, 9)] {
            println!(
                "unit_in=[{},{}] unit_out={}",
                tag,
                payload,
                show(echo_unit(CEnum { tag, payload }))
            );
        }
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar user enum value host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=uservalown", "host-owned");
    let llvm_host = compile_host("static=uservalllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "in=[0,0] echo=[0,0] next=[1,1] desc=7\nin=[1,5] echo=[1,5] next=[2,1] desc=5\nin=[2,1] echo=[2,1] next=[1,10] desc=100\nin=[2,0] echo=[2,0] next=[0,0] desc=10\nin=[2,7] echo=[2,1] next=[1,10] desc=100\nunit_in=[0,0] unit_out=[0,0]\nunit_in=[1,0] unit_out=[1,0]\nunit_in=[5,9] unit_out=[1,0]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_user_enums_match_llvm() {
    let temp = TempDir::new("extern-scalar-user-enums");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CEnum { pub tag: i64, pub payload: i64 }
#[unsafe(no_mangle)]
pub extern "C" fn rs_shape_next(x: CEnum) -> CEnum {
    match x.tag {
        0 => CEnum { tag: 1, payload: 4 },
        1 => CEnum {
            tag: 2,
            payload: if x.payload != 0 { 7 } else { 0 },
        },
        2 if x.payload == 0 => CEnum { tag: 0, payload: 0 },
        _ => CEnum { tag: 3, payload: 0 },
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_unit_next(x: CEnum) -> CEnum {
    if x.tag == 0 {
        CEnum { tag: 1, payload: 0 }
    } else {
        CEnum { tag: 0, payload: 0 }
    }
}
"#,
    )
    .expect("write scalar user enum value bridge");
    let bridge = temp.path().join("libocto_user_enum_value_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_user_enum_values.octo");
    fs::write(
        &source,
        r#"enum Shape:
    Dot
    Circle(Int)
    Flag(Bool)

enum Unit:
    A
    B

extern "C":
    def rs_shape_next(x: Shape) -> Shape
    def rs_unit_next(x: Unit) -> Unit

def show_shape(x: Shape):
    match x:
        case Shape.Dot:
            print(0)
        case Shape.Circle(v):
            print(1)
            print(v)
        case Shape.Flag(b):
            print(2)
            if b:
                print(1)
            else:
                print(0)

def show_unit(x: Unit):
    match x:
        case Unit.A:
            print("a")
        case Unit.B:
            print("b")

def main():
    show_shape(rs_shape_next(Shape.Dot))
    show_shape(rs_shape_next(Shape.Circle(9)))
    show_shape(rs_shape_next(Shape.Flag(False)))
    show_shape(rs_shape_next(Shape.Flag(True)))
    show_unit(rs_unit_next(Unit.A))
    show_unit(rs_unit_next(Unit.B))
"#,
    )
    .expect("write extern scalar user enum value fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "1\n4\n2\n1\n0\n2\n0\nb\na\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_affine_user_enum_lists() {
    let temp = TempDir::new("library-affine-user-enum-lists");
    let source = temp.path().join("owned_affine_user_enums.octo");
    fs::write(
        &source,
        r#"enum Msg:
    Blank
    Count(Int)
    Flag(Bool)
    Text(Str)
    Note(Str)

export "C" def count_msgs(xs: List[Msg]) -> Int:
    n = 0
    for i in 0..len(xs):
        match xs[i].clone():
            case Msg.Blank:
                n += 1
            case Msg.Count(v):
                n += v
            case Msg.Flag(b):
                if b:
                    n += 10
                else:
                    n += 20
            case Msg.Text(s):
                n += len(s)
            case Msg.Note(s):
                n += 100 + len(s)
    return n

export "C" def echo_msgs(xs: List[Msg]) -> List[Msg]:
    return xs

export "C" def make_msgs() -> List[Msg]:
    return [Msg.Text("ab" + "c"), Msg.Note("lit"), Msg.Count(7), Msg.Flag(True), Msg.Blank]

export "C" def echo_deep(xs: List[List[Msg]]) -> List[List[Msg]]:
    return xs

export "C" def make_deep() -> List[List[Msg]]:
    return [[Msg.Text("a" + "b")], [Msg.Note("z"), Msg.Count(2)]]

export "C" def opt_msgs(x: Option[List[Msg]]) -> Option[List[Msg]]:
    return x

enum Item:
    Text(Str)
    Count(Int)
    Flag(Bool)
    Blank

export "C" def echo_items(xs: List[Item]) -> List[Item]:
    return xs

export "C" def make_items() -> List[Item]:
    return [Item.Text("lit"), Item.Count(3), Item.Flag(False), Item.Blank]
"#,
    )
    .expect("write affine user enum list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libaffuserenumown.a");
    let llvm_archive = temp.path().join("libaffuserenumllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CEnumAffine { tag: i64, payload: i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut CEnumAffine, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CNestedList { ptr: *mut CList, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionList { tag: i64, value: CList }
unsafe extern "C" {
    fn count_msgs(xs: CList) -> i64;
    fn echo_msgs(xs: CList) -> CList;
    fn make_msgs() -> CList;
    fn echo_deep(xs: CNestedList) -> CNestedList;
    fn make_deep() -> CNestedList;
    fn opt_msgs(x: COptionList) -> COptionList;
    fn echo_items(xs: CList) -> CList;
    fn make_items() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_str(s: &str) -> (i64, i64) {
    let p = unsafe { octo_alloc(s.len() as i64) };
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
    (p as i64, s.len() as i64)
}
fn alloc_rows(rows: &[(i64, i64, i64)]) -> CList {
    let p = unsafe { octo_alloc((rows.len() * 24) as i64) } as *mut CEnumAffine;
    for (index, (tag, payload, len)) in rows.iter().enumerate() {
        unsafe {
            p.add(index).write(CEnumAffine {
                tag: *tag,
                payload: *payload,
                len: *len,
            })
        };
    }
    CList { ptr: p, len: rows.len() as i64 }
}
fn read_string(row: &CEnumAffine) -> String {
    let bytes = if row.payload == 0 || row.len == 0 {
        vec![]
    } else {
        unsafe { std::slice::from_raw_parts(row.payload as *const u8, row.len as usize) }.to_vec()
    };
    if row.payload != 0 {
        unsafe { octo_free(row.payload as *mut u8) };
    }
    String::from_utf8(bytes).unwrap()
}
fn take_rows(list: CList) -> Vec<CEnumAffine> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rows
}
fn show_rows(list: CList) -> String {
    take_rows(list)
        .iter()
        .map(|row| match row.tag {
            0 => "B".to_string(),
            1 => format!("C{}", row.payload),
            2 => {
                if row.payload != 0 {
                    "Ft".to_string()
                } else {
                    "Ff".to_string()
                }
            }
            3 => format!("T{}", read_string(row)),
            4 => format!("N{}", read_string(row)),
            tag => format!("?{tag}:{}", row.payload),
        })
        .collect::<Vec<_>>()
        .join(";")
}
fn show_items(list: CList) -> String {
    take_rows(list)
        .iter()
        .map(|row| match row.tag {
            0 => format!("T{}", read_string(row)),
            1 => format!("C{}", row.payload),
            2 => {
                if row.payload != 0 {
                    "Ft".to_string()
                } else {
                    "Ff".to_string()
                }
            }
            3 => "B".to_string(),
            tag => format!("?{tag}:{}", row.payload),
        })
        .collect::<Vec<_>>()
        .join(";")
}
fn show_deep(list: CNestedList) -> String {
    let outer = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    outer
        .iter()
        .map(|inner| format!("{}:{}", inner.len, show_rows(*inner)))
        .collect::<Vec<_>>()
        .join("|")
}
fn main() {
    unsafe {
        let (p1, l1) = alloc_str("hi");
        let (p2, l2) = alloc_str("out");
        println!(
            "count={}",
            count_msgs(alloc_rows(&[
                (0, 0, 0),
                (1, 7, 0),
                (2, 5, 0),
                (3, p1, l1),
                (9, p2, l2),
            ]))
        );
        let (p1, l1) = alloc_str("hi");
        let (p2, l2) = alloc_str("out");
        println!(
            "echo={}",
            show_rows(echo_msgs(alloc_rows(&[
                (0, 0, 0),
                (1, 7, 0),
                (2, 5, 0),
                (3, p1, l1),
                (9, p2, l2),
            ])))
        );
        println!("made={}", show_rows(make_msgs()));
        println!("deep={}", show_deep(make_deep()));
        let (p1, l1) = alloc_str("xy");
        let inner = alloc_rows(&[(3, p1, l1), (1, 2, 0)]);
        let outer_ptr = octo_alloc(16) as *mut CList;
        outer_ptr.write(inner);
        let echoed = echo_deep(CNestedList {
            ptr: outer_ptr,
            len: 1,
        });
        println!("echo_deep={}", show_deep(echoed));
        let (p1, l1) = alloc_str("op");
        let some = opt_msgs(COptionList {
            tag: 0,
            value: alloc_rows(&[(4, p1, l1)]),
        });
        println!("opt={}:{}", some.tag, show_rows(some.value));
        let none = opt_msgs(COptionList {
            tag: 1,
            value: CList {
                ptr: std::ptr::null_mut(),
                len: 0,
            },
        });
        println!("opt_none={}:{}", none.tag, none.value.len);
        let (p1, l1) = alloc_str("ab");
        println!(
            "item_echo={}",
            show_items(echo_items(alloc_rows(&[
                (0, p1, l1),
                (1, 5, 0),
                (2, 9, 0),
                (3, 0, 0),
                (8, 0, 0),
            ])))
        );
        println!("item_made={}", show_items(make_items()));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write affine user enum list host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=affuserenumown", "host-owned");
    let llvm_host = compile_host("static=affuserenumllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "count=123\necho=B;C7;Ft;Thi;Nout\nmade=Tabc;Nlit;C7;Ft;B\ndeep=1:Tab|2:Nz;C2\necho_deep=2:Txy;C2\nopt=0:Nop\nopt_none=1:0\nitem_echo=Tab;C5;Ft;B;B\nitem_made=Tlit;C3;Ff;B\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_library_exports_affine_user_enums() {
    let temp = TempDir::new("library-affine-user-enums");
    let source = temp.path().join("owned_affine_user_enum_values.octo");
    fs::write(
        &source,
        r#"enum Msg:
    Blank
    Count(Int)
    Flag(Bool)
    Text(Str)
    Note(Str)

enum Item:
    Text(Str)
    Count(Int)
    Flag(Bool)
    Blank

export "C" def echo_msg(x: Msg) -> Msg:
    return x

export "C" def next_msg(x: Msg) -> Msg:
    match x:
        case Msg.Blank:
            return Msg.Count(3)
        case Msg.Count(v):
            return Msg.Flag(v > 0)
        case Msg.Flag(b):
            if b:
                return Msg.Text("yes")
            return Msg.Note("no")
        case Msg.Text(s):
            return Msg.Text("[" + s + "]")
        case Msg.Note(s):
            return Msg.Count(len(s))

export "C" def describe_msg(x: Msg) -> Int:
    match x:
        case Msg.Blank:
            return 10
        case Msg.Count(v):
            return 20 + v
        case Msg.Flag(b):
            if b:
                return 31
            return 30
        case Msg.Text(s):
            return 40 + len(s)
        case Msg.Note(s):
            return 50 + len(s)

export "C" def make_msg() -> Msg:
    return Msg.Text("ab" + "c")

export "C" def lit_msg() -> Msg:
    return Msg.Text("lit")

export "C" def echo_item(x: Item) -> Item:
    return x

export "C" def make_item() -> Item:
    return Item.Text("it" + "em")
"#,
    )
    .expect("write affine user enum value library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libaffvalown.a");
    let llvm_archive = temp.path().join("libaffvalllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CEnumAffine { tag: i64, payload: i64, len: i64 }
unsafe extern "C" {
    fn echo_msg(x: CEnumAffine) -> CEnumAffine;
    fn next_msg(x: CEnumAffine) -> CEnumAffine;
    fn describe_msg(x: CEnumAffine) -> i64;
    fn make_msg() -> CEnumAffine;
    fn lit_msg() -> CEnumAffine;
    fn echo_item(x: CEnumAffine) -> CEnumAffine;
    fn make_item() -> CEnumAffine;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_str(s: &[u8]) -> (i64, i64) {
    let p = unsafe { octo_alloc(s.len() as i64) };
    if !s.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
    }
    (p as i64, s.len() as i64)
}
fn msg_text(s: &[u8]) -> CEnumAffine {
    let (payload, len) = alloc_str(s);
    CEnumAffine { tag: 3, payload, len }
}
fn msg_note(s: &[u8]) -> CEnumAffine {
    let (payload, len) = alloc_str(s);
    CEnumAffine { tag: 4, payload, len }
}
fn item_text(s: &[u8]) -> CEnumAffine {
    let (payload, len) = alloc_str(s);
    CEnumAffine { tag: 0, payload, len }
}
fn take_bytes(ptr: i64, len: i64) -> Vec<u8> {
    if ptr == 0 || len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    }
}
fn show_msg(row: CEnumAffine) -> String {
    if row.tag == 3 || row.tag == 4 {
        let data = take_bytes(row.payload, row.len);
        if row.payload != 0 {
            unsafe { octo_free(row.payload as *mut u8) };
        }
        format!("[{},{}]", row.tag, String::from_utf8(data).unwrap())
    } else {
        format!("[{},{},{}]", row.tag, row.payload, row.len)
    }
}
fn show_item(row: CEnumAffine) -> String {
    if row.tag == 0 {
        let data = take_bytes(row.payload, row.len);
        if row.payload != 0 {
            unsafe { octo_free(row.payload as *mut u8) };
        }
        format!("[{},{}]", row.tag, String::from_utf8(data).unwrap())
    } else {
        format!("[{},{},{}]", row.tag, row.payload, row.len)
    }
}
fn main() {
    unsafe {
        println!("{}", display_echo(CEnumAffine { tag: 0, payload: 0, len: 0 }));
        println!("{}", describe_msg(CEnumAffine { tag: 0, payload: 0, len: 0 }));
        println!("{}", display_echo(CEnumAffine { tag: 1, payload: 5, len: 0 }));
        println!("{}", describe_msg(CEnumAffine { tag: 1, payload: 5, len: 0 }));
        println!("{}", display_echo(CEnumAffine { tag: 2, payload: 7, len: 0 }));
        println!("{}", describe_msg(CEnumAffine { tag: 2, payload: 7, len: 0 }));
        println!("{}", describe_msg(CEnumAffine { tag: 2, payload: 0, len: 0 }));
        println!("{}", display_echo(msg_text(b"hi")));
        println!("{}", describe_msg(msg_text(b"hi")));
        println!("{}", display_echo(msg_note(b"abcd")));
        println!("{}", describe_msg(msg_note(b"abcd")));
        println!("{}", display_echo(next_msg(CEnumAffine { tag: 1, payload: 5, len: 0 })));
        println!("{}", display_echo(next_msg(CEnumAffine { tag: 1, payload: 0, len: 0 })));
        println!("{}", display_echo(next_msg(CEnumAffine { tag: 2, payload: 1, len: 0 })));
        println!("{}", display_echo(next_msg(CEnumAffine { tag: 2, payload: 0, len: 0 })));
        println!("{}", display_echo(next_msg(msg_text(b"hi"))));
        println!("{}", display_echo(next_msg(msg_note(b"abc"))));
        println!("{}", display_echo(make_msg()));
        println!("{}", display_echo(lit_msg()));
        let (payload, len) = alloc_str(b"zz");
        println!("{}", display_echo(CEnumAffine { tag: 99, payload, len }));
        println!("{}", display_item(echo_item(item_text(b"item"))));
        println!("{}", display_item(make_item()));
        println!("{}", display_item(echo_item(CEnumAffine { tag: 77, payload: 0, len: 0 })));
        octo_runtime_finish();
    }
}
fn display_echo(row: CEnumAffine) -> String {
    let out = unsafe { echo_msg(row) };
    show_msg(out)
}
fn display_item(row: CEnumAffine) -> String {
    let out = unsafe { echo_item(row) };
    show_item(out)
}
"#,
    )
    .expect("write affine user enum value host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=affvalown", "host-owned");
    let llvm_host = compile_host("static=affvalllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "[0,0,0]\n10\n[1,5,0]\n25\n[2,1,0]\n31\n30\n[3,hi]\n42\n[4,abcd]\n54\n[2,1,0]\n[2,0,0]\n[3,yes]\n[4,no]\n[3,[hi]]\n[1,3,0]\n[3,abc]\n[3,lit]\n[4,zz]\n[0,item]\n[0,item]\n[3,0,0]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_library_exports_affine_user_structs() {
    let temp = TempDir::new("library-affine-user-structs");
    let source = temp.path().join("owned_affine_user_structs.octo");
    fs::write(
        &source,
        r#"struct Rec:
    id: Int
    name: Str

struct Packed:
    id: Int
    flag: Bool
    tag: Str
    note: Str

export "C" def echo_rec(x: Rec) -> Rec:
    return x

export "C" def next_rec(x: Rec) -> Rec:
    return Rec(x.id + 1, "[" + x.name + "]")

export "C" def rec_len(x: Rec) -> Int:
    return x.id + len(x.name)

export "C" def make_rec(n: Int) -> Rec:
    return Rec(n, "ab" + "cd")

export "C" def lit_rec() -> Rec:
    return Rec(7, "lit")

export "C" def echo_packed(x: Packed) -> Packed:
    return x

export "C" def make_packed() -> Packed:
    return Packed(4, True, "p" + "q", "lit")

export "C" def echo_recs(xs: List[Rec]) -> List[Rec]:
    return xs

export "C" def make_recs() -> List[Rec]:
    return [Rec(0, "a" + "b"), Rec(1, "lit")]

export "C" def count_recs(xs: List[Rec]) -> Int:
    total: Int = 0
    for i in 0..len(xs):
        total += xs[i].id + len(xs[i].name)
    return total

export "C" def echo_deep(xs: List[List[Packed]]) -> List[List[Packed]]:
    return xs

export "C" def make_deep() -> List[List[Packed]]:
    return [[Packed(1, False, "z", "w")], [Packed(2, True, "m" + "n", "op")]]

export "C" def opt_recs(x: Option[List[Rec]]) -> Option[List[Rec]]:
    return x
"#,
    )
    .expect("write affine user struct library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libaffstructown.a");
    let llvm_archive = temp.path().join("libaffstructllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CRec { id: i64, name_ptr: i64, name_len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CPacked { id: i64, flag: i64, tag_ptr: i64, tag_len: i64, note_ptr: i64, note_len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CListRec { ptr: *mut CRec, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CListPacked { ptr: *mut CPacked, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CNestedPacked { ptr: *mut CListPacked, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionRecs { tag: i64, value: CListRec }
unsafe extern "C" {
    fn echo_rec(x: CRec) -> CRec;
    fn next_rec(x: CRec) -> CRec;
    fn rec_len(x: CRec) -> i64;
    fn make_rec(n: i64) -> CRec;
    fn lit_rec() -> CRec;
    fn echo_packed(x: CPacked) -> CPacked;
    fn make_packed() -> CPacked;
    fn echo_recs(xs: CListRec) -> CListRec;
    fn make_recs() -> CListRec;
    fn count_recs(xs: CListRec) -> i64;
    fn echo_deep(xs: CNestedPacked) -> CNestedPacked;
    fn make_deep() -> CNestedPacked;
    fn opt_recs(x: COptionRecs) -> COptionRecs;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_str(s: &str) -> (i64, i64) {
    let p = unsafe { octo_alloc(s.len() as i64) };
    if !s.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
    }
    (p as i64, s.len() as i64)
}
fn rec(id: i64, name: &str) -> CRec {
    let (name_ptr, name_len) = alloc_str(name);
    CRec { id, name_ptr, name_len }
}
fn raw_packed(id: i64, flag: i64, tag: &str, note: &str) -> CPacked {
    let (tag_ptr, tag_len) = alloc_str(tag);
    let (note_ptr, note_len) = alloc_str(note);
    CPacked { id, flag, tag_ptr, tag_len, note_ptr, note_len }
}
fn packed(id: i64, flag: bool, tag: &str, note: &str) -> CPacked {
    raw_packed(id, if flag { 1 } else { 0 }, tag, note)
}
fn take_string(ptr: i64, len: i64, should_free: bool) -> String {
    let bytes = if ptr == 0 || len == 0 {
        vec![]
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    if should_free && ptr != 0 {
        unsafe { octo_free(ptr as *mut u8) };
    }
    String::from_utf8(bytes).unwrap()
}
fn show_rec(row: CRec) -> String {
    format!("{}:{}", row.id, take_string(row.name_ptr, row.name_len, true))
}
fn show_packed(row: CPacked) -> String {
    let flag = if row.flag != 0 { "T" } else { "F" };
    let tag = take_string(row.tag_ptr, row.tag_len, true);
    let note = take_string(row.note_ptr, row.note_len, true);
    format!("{}:{}:{}:{}", row.id, flag, tag, note)
}
fn alloc_recs(rows: &[(i64, &str)]) -> CListRec {
    let p = unsafe { octo_alloc((rows.len() * 24) as i64) } as *mut CRec;
    for (index, (id, name)) in rows.iter().enumerate() {
        unsafe { p.add(index).write(rec(*id, name)) };
    }
    CListRec { ptr: p, len: rows.len() as i64 }
}
fn take_recs(list: CListRec) -> Vec<CRec> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rows
}
fn show_recs(list: CListRec) -> String {
    take_recs(list)
        .iter()
        .map(|row| show_rec(*row))
        .collect::<Vec<_>>()
        .join(";")
}
fn alloc_packed_rows(rows: &[(i64, bool, &str, &str)]) -> CListPacked {
    let p = unsafe { octo_alloc((rows.len() * 48) as i64) } as *mut CPacked;
    for (index, (id, flag, tag, note)) in rows.iter().enumerate() {
        unsafe { p.add(index).write(packed(*id, *flag, tag, note)) };
    }
    CListPacked { ptr: p, len: rows.len() as i64 }
}
fn take_packed(list: CListPacked) -> Vec<CPacked> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rows
}
fn show_packed_list(list: CListPacked) -> String {
    take_packed(list)
        .iter()
        .map(|row| show_packed(*row))
        .collect::<Vec<_>>()
        .join(";")
}
fn alloc_nested_packed(groups: &[Vec<(i64, bool, &str, &str)>]) -> CNestedPacked {
    let p = unsafe { octo_alloc((groups.len() * 16) as i64) } as *mut CListPacked;
    for (index, group) in groups.iter().enumerate() {
        unsafe { p.add(index).write(alloc_packed_rows(group)) };
    }
    CNestedPacked { ptr: p, len: groups.len() as i64 }
}
fn show_nested(list: CNestedPacked) -> String {
    let outer = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    outer
        .iter()
        .map(|inner| show_packed_list(*inner))
        .collect::<Vec<_>>()
        .join("|")
}
fn main() {
    unsafe {
        println!("echo={}", show_rec(echo_rec(rec(3, "hi"))));
        println!("len={}", rec_len(rec(5, "abcd")));
        println!("next={}", show_rec(next_rec(rec(3, "hi"))));
        println!("made={}", show_rec(make_rec(8)));
        println!("lit={}", show_rec(lit_rec()));
        println!("packed={}", show_packed(echo_packed(packed(2, true, "ab", "xyz"))));
        println!(
            "packed_norm={}",
            show_packed(echo_packed(raw_packed(6, 2, "u", "v")))
        );
        println!("packed_made={}", show_packed(make_packed()));
        println!("count={}", count_recs(alloc_recs(&[(0, "a"), (2, "bbb")])));
        println!(
            "echo_recs={}",
            show_recs(echo_recs(alloc_recs(&[(1, "xy"), (4, "")])))
        );
        println!("made_recs={}", show_recs(make_recs()));
        println!(
            "echo_deep={}",
            show_nested(echo_deep(alloc_nested_packed(&[
                vec![(1, false, "z", "w")],
                vec![(2, true, "mn", "op")],
            ])))
        );
        println!("made_deep={}", show_nested(make_deep()));
        let some = opt_recs(COptionRecs { tag: 0, value: alloc_recs(&[(5, "op")]) });
        println!("opt={}:{}", some.tag, show_recs(some.value));
        let none = opt_recs(COptionRecs {
            tag: 1,
            value: CListRec { ptr: std::ptr::null_mut(), len: 0 },
        });
        println!("opt_none={}:{}", none.tag, none.value.len);
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write affine user struct host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=affstructown", "host-owned");
    let llvm_host = compile_host("static=affstructllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo=3:hi\nlen=9\nnext=4:[hi]\nmade=8:abcd\nlit=7:lit\npacked=2:T:ab:xyz\npacked_norm=6:T:u:v\npacked_made=4:T:pq:lit\ncount=6\necho_recs=1:xy;4:\nmade_recs=0:ab;1:lit\necho_deep=1:F:z:w|2:T:mn:op\nmade_deep=1:F:z:w|2:T:mn:op\nopt=0:5:op\nopt_none=1:0\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_affine_user_structs_match_llvm() {
    let temp = TempDir::new("extern-affine-user-structs");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CRec { pub id: i64, pub name_ptr: i64, pub name_len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPacked { pub id: i64, pub flag: i64, pub tag_ptr: i64, pub tag_len: i64, pub note_ptr: i64, pub note_len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut CRec, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn alloc_bytes(bytes: &[u8]) -> (i64, i64) {
    let p = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len()) };
    }
    (p as i64, bytes.len() as i64)
}
fn take_freed(ptr: i64, len: i64) -> Vec<u8> {
    let bytes = if ptr == 0 || len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    if ptr != 0 {
        unsafe { octo_free(ptr as *mut u8) };
    }
    bytes
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rec_bump(x: CRec) -> CRec {
    let data = take_freed(x.name_ptr, x.name_len);
    let mut out = Vec::with_capacity(data.len() + 2);
    out.push(b'<');
    out.extend_from_slice(&data);
    out.push(b'>');
    let (name_ptr, name_len) = alloc_bytes(&out);
    CRec { id: x.id + 1, name_ptr, name_len }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rec_len(x: CRec) -> i64 {
    let len = x.name_len;
    let _ = take_freed(x.name_ptr, x.name_len);
    x.id + len
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_make_packed() -> CPacked {
    let (tag_ptr, tag_len) = alloc_bytes(b"pq");
    let (note_ptr, note_len) = alloc_bytes(b"lit");
    CPacked { id: 4, flag: 1, tag_ptr, tag_len, note_ptr, note_len }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_packed_flag(x: CPacked) -> i64 {
    let tag_len = x.tag_len;
    let flag = if x.flag != 0 { 1 } else { 0 };
    let _ = take_freed(x.tag_ptr, x.tag_len);
    let _ = take_freed(x.note_ptr, x.note_len);
    100 * tag_len + 10 * flag + x.id
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_bump_recs(xs: CList) -> CList {
    let raw: Vec<CRec> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr as *mut u8) };
    }
    let out_ptr = unsafe { octo_alloc((raw.len() * 24) as i64) } as *mut CRec;
    for (index, row) in raw.iter().enumerate() {
        let data = take_freed(row.name_ptr, row.name_len);
        let mut out = Vec::with_capacity(data.len() + 2);
        out.push(b'[');
        out.extend_from_slice(&data);
        out.push(b']');
        let (name_ptr, name_len) = alloc_bytes(&out);
        unsafe {
            out_ptr.add(index).write(CRec {
                id: row.id + 1,
                name_ptr,
                name_len,
            })
        };
    }
    CList { ptr: out_ptr, len: raw.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_make_recs() -> CList {
    let out_ptr = unsafe { octo_alloc(48) } as *mut CRec;
    let (p1, l1) = alloc_bytes(b"new");
    let (p2, l2) = alloc_bytes(b"two");
    unsafe {
        out_ptr.add(0).write(CRec { id: 7, name_ptr: p1, name_len: l1 });
        out_ptr.add(1).write(CRec { id: 8, name_ptr: p2, name_len: l2 });
    }
    CList { ptr: out_ptr, len: 2 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_recs_len(xs: CList) -> i64 {
    let raw: Vec<CRec> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr as *mut u8) };
    }
    let mut total = 0;
    for row in raw {
        total += row.id + row.name_len;
        let _ = take_freed(row.name_ptr, row.name_len);
    }
    total
}
"#,
    )
    .expect("write affine user struct bridge");
    let bridge = temp.path().join("libocto_affine_user_struct_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_affine_user_structs.octo");
    fs::write(
        &source,
        r#"struct Rec:
    id: Int
    name: Str

struct Packed:
    id: Int
    flag: Bool
    tag: Str
    note: Str

extern "C":
    def rs_rec_bump(x: Rec) -> Rec
    def rs_rec_len(x: Rec) -> Int
    def rs_make_packed() -> Packed
    def rs_packed_flag(x: Packed) -> Int
    def rs_bump_recs(xs: List[Rec]) -> List[Rec]
    def rs_make_recs() -> List[Rec]
    def rs_recs_len(xs: List[Rec]) -> Int

def show_rec(r: Rec):
    print(r.id)
    print(r.name)

def show_packed(p: Packed):
    print(p.id)
    if p.flag:
        print(1)
    else:
        print(0)
    print(p.tag)
    print(p.note)

def main():
    r: Rec = rs_rec_bump(Rec(1, "hi" + "!"))
    show_rec(r)
    print(rs_rec_len(Rec(5, "abc" + "!")))
    show_packed(rs_make_packed())
    print(rs_packed_flag(Packed(2, True, "xy" + "z", "note" + "!")))
    rs: List[Rec] = rs_bump_recs([Rec(1, "a" + "b"), Rec(3, "lit")])
    print(len(rs))
    for i in 0..len(rs):
        row: Rec = rs[i].clone()
        show_rec(row)
    ms: List[Rec] = rs_make_recs()
    print(len(ms))
    for i in 0..len(ms):
        row: Rec = ms[i].clone()
        show_rec(row)
    print(rs_recs_len([Rec(2, "q" + "w")]))
"#,
    )
    .expect("write extern affine user struct fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "2\n<hi!>\n9\n4\n1\npq\nlit\n312\n2\n2\n[ab]\n4\n[lit]\n2\n7\nnew\n8\ntwo\n4\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_affine_struct_options_and_results() {
    let temp = TempDir::new("library-affine-struct-enums");
    let source = temp.path().join("owned_affine_struct_enums.octo");
    fs::write(
        &source,
        r#"struct Rec:
    id: Int
    name: Str

struct Packed:
    id: Int
    flag: Bool
    tag: Str

struct Small:
    v: Int

struct RecB:
    id: Int
    flag: Bool
    name: Str

export "C" def opt_echo(x: Option[Rec]) -> Option[Rec]:
    return x

export "C" def opt_make(n: Int, name: Str) -> Option[Rec]:
    if n < 0:
        none: Option[Rec] = None
        return none
    return Some(Rec(n, name))

export "C" def opt_lit() -> Option[Rec]:
    return Some(Rec(7, "lit"))

export "C" def res_echo(x: Result[Rec, Packed]) -> Result[Rec, Packed]:
    return x

export "C" def res_make(ok: Bool, n: Int, name: Str) -> Result[Rec, Packed]:
    if ok:
        return Ok(Rec(n, name))
    return Err(Packed(n, True, name))

export "C" def opt_rows_echo(xs: List[Option[Rec]]) -> List[Option[Rec]]:
    return xs

export "C" def opt_rows_make() -> List[Option[Rec]]:
    none: Option[Rec] = None
    return [Some(Rec(1, "a" + "b")), none, Some(Rec(3, "lit"))]

export "C" def res_rows_echo(xs: List[Result[Rec, Packed]]) -> List[Result[Rec, Packed]]:
    return xs

export "C" def res_rows_make() -> List[Result[Rec, Packed]]:
    er: Str = "x" + "y"
    return [Ok(Rec(4, "m" + "n")), Err(Packed(5, False, er)), Ok(Rec(6, "z"))]

export "C" def mixed_echo(x: Result[Rec, Small]) -> Result[Rec, Small]:
    return x

export "C" def mixed_make(ok: Bool, n: Int) -> Result[Rec, Small]:
    if ok:
        return Ok(Rec(n, "m" + "x"))
    return Err(Small(n))

export "C" def rev_echo(x: Result[Packed, Rec]) -> Result[Packed, Rec]:
    return x

export "C" def recb_opt_echo(x: Option[RecB]) -> Option[RecB]:
    return x

export "C" def recb_opt_make(flag: Bool, n: Int) -> Option[RecB]:
    return Some(RecB(n, flag, "q" + "r"))

export "C" def nested_rows_echo(xs: List[List[Option[Rec]]]) -> List[List[Option[Rec]]]:
    return xs

export "C" def nested_rows_make() -> List[List[Option[Rec]]]:
    none_a: Option[Rec] = None
    none_b: Option[Rec] = None
    return [[Some(Rec(1, "a" + "b")), none_a], [none_b, Some(Rec(2, "c"))]]

export "C" def opt_rows_opt_echo(x: Option[List[Option[Rec]]]) -> Option[List[Option[Rec]]]:
    return x

export "C" def opt_rows_opt_make(flag: Bool) -> Option[List[Option[Rec]]]:
    if not flag:
        none: Option[List[Option[Rec]]] = None
        return none
    none_row: Option[Rec] = None
    return Some([Some(Rec(8, "q" + "r")), none_row])
"#,
    )
    .expect("write affine struct enum library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libaffenumown.a");
    let llvm_archive = temp.path().join("libaffenumllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct COptRec { tag: i64, id: i64, name_ptr: i64, name_len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptRecB { tag: i64, id: i64, flag: i64, name_ptr: i64, name_len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResRecPacked { tag: i64, w0: i64, w1: i64, w2: i64, w3: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResRecSmall { tag: i64, w0: i64, w1: i64, w2: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResPackedRec { tag: i64, w0: i64, w1: i64, w2: i64, w3: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptRow { tag: i64, id: i64, name_ptr: i64, name_len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResRow { tag: i64, w0: i64, w1: i64, w2: i64, w3: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CListOptRows { ptr: *mut COptRow, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CListResRows { ptr: *mut CResRow, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CListOptRowsHandle { ptr: *mut CListOptRows, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptOptRows { tag: i64, value: CListOptRows }
unsafe extern "C" {
    fn opt_echo(x: COptRec) -> COptRec;
    fn opt_make(n: i64, name_ptr: i64, name_len: i64) -> COptRec;
    fn opt_lit() -> COptRec;
    fn res_echo(x: CResRecPacked) -> CResRecPacked;
    fn res_make(ok: bool, n: i64, name_ptr: i64, name_len: i64) -> CResRecPacked;
    fn opt_rows_echo(xs: CListOptRows) -> CListOptRows;
    fn opt_rows_make() -> CListOptRows;
    fn res_rows_echo(xs: CListResRows) -> CListResRows;
    fn res_rows_make() -> CListResRows;
    fn mixed_echo(x: CResRecSmall) -> CResRecSmall;
    fn mixed_make(ok: bool, n: i64) -> CResRecSmall;
    fn rev_echo(x: CResPackedRec) -> CResPackedRec;
    fn recb_opt_echo(x: COptRecB) -> COptRecB;
    fn recb_opt_make(flag: bool, n: i64) -> COptRecB;
    fn nested_rows_echo(xs: CListOptRowsHandle) -> CListOptRowsHandle;
    fn nested_rows_make() -> CListOptRowsHandle;
    fn opt_rows_opt_echo(x: COptOptRows) -> COptOptRows;
    fn opt_rows_opt_make(flag: bool) -> COptOptRows;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_str(s: &str) -> (i64, i64) {
    let p = unsafe { octo_alloc(s.len() as i64) };
    if !s.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
    }
    (p as i64, s.len() as i64)
}
fn take_str(ptr: i64, len: i64) -> String {
    let bytes = if ptr == 0 || len == 0 {
        vec![]
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    if ptr != 0 {
        unsafe { octo_free(ptr as *mut u8) };
    }
    String::from_utf8(bytes).unwrap()
}
fn opt_rec_some(id: i64, name: &str) -> COptRec {
    let (name_ptr, name_len) = alloc_str(name);
    COptRec { tag: 0, id, name_ptr, name_len }
}
fn opt_rec_none() -> COptRec {
    COptRec { tag: 1, id: 0, name_ptr: 0, name_len: 0 }
}
fn show_opt_rec(r: COptRec) -> String {
    if r.tag == 0 {
        format!("s:{}:{}", r.id, take_str(r.name_ptr, r.name_len))
    } else {
        format!("n:{}", r.id == 0 && r.name_ptr == 0 && r.name_len == 0)
    }
}
fn res_rp_ok(id: i64, name: &str) -> CResRecPacked {
    let (name_ptr, name_len) = alloc_str(name);
    CResRecPacked { tag: 0, w0: id, w1: name_ptr, w2: name_len, w3: 0 }
}
fn res_rp_err(id: i64, flag: bool, tag: &str) -> CResRecPacked {
    let (tag_ptr, tag_len) = alloc_str(tag);
    CResRecPacked { tag: 1, w0: id, w1: if flag { 1 } else { 0 }, w2: tag_ptr, w3: tag_len }
}
fn show_res_rp(r: CResRecPacked) -> String {
    if r.tag == 0 {
        format!("o:{}:{}:pad{}", r.w0, take_str(r.w1, r.w2), r.w3 == 0)
    } else {
        format!("e:{}:{}:{}", r.w0, if r.w1 != 0 { "T" } else { "F" }, take_str(r.w2, r.w3))
    }
}
fn res_rs_ok(id: i64, name: &str) -> CResRecSmall {
    let (name_ptr, name_len) = alloc_str(name);
    CResRecSmall { tag: 0, w0: id, w1: name_ptr, w2: name_len }
}
fn res_rs_err(v: i64) -> CResRecSmall {
    CResRecSmall { tag: 1, w0: v, w1: 0, w2: 0 }
}
fn show_mixed(r: CResRecSmall) -> String {
    if r.tag == 0 {
        format!("o:{}:{}", r.w0, take_str(r.w1, r.w2))
    } else {
        format!("e:{}:pad{}", r.w0, r.w1 == 0 && r.w2 == 0)
    }
}
fn res_pr_ok(id: i64, flag: bool, tag: &str) -> CResPackedRec {
    let (tag_ptr, tag_len) = alloc_str(tag);
    CResPackedRec { tag: 0, w0: id, w1: if flag { 1 } else { 0 }, w2: tag_ptr, w3: tag_len }
}
fn res_pr_err_rec(id: i64, name: &str) -> CResPackedRec {
    let (name_ptr, name_len) = alloc_str(name);
    CResPackedRec { tag: 1, w0: id, w1: name_ptr, w2: name_len, w3: 0 }
}
fn show_rev(r: CResPackedRec) -> String {
    if r.tag == 0 {
        format!("o:{}:{}:{}", r.w0, if r.w1 != 0 { "T" } else { "F" }, take_str(r.w2, r.w3))
    } else {
        format!("e:{}:{}:pad{}", r.w0, take_str(r.w1, r.w2), r.w3 == 0)
    }
}
fn opt_recb_some(id: i64, flag: i64, name: &str) -> COptRecB {
    let (name_ptr, name_len) = alloc_str(name);
    COptRecB { tag: 0, id, flag, name_ptr, name_len }
}
fn opt_recb_none() -> COptRecB {
    COptRecB { tag: 1, id: 0, flag: 0, name_ptr: 0, name_len: 0 }
}
fn show_opt_recb(r: COptRecB) -> String {
    if r.tag == 0 {
        format!("s:{}:{}:{}", r.id, r.flag, take_str(r.name_ptr, r.name_len))
    } else {
        format!("n:{}", r.id == 0 && r.flag == 0 && r.name_ptr == 0 && r.name_len == 0)
    }
}
fn opt_row_some(id: i64, name: &str) -> COptRow {
    let (name_ptr, name_len) = alloc_str(name);
    COptRow { tag: 0, id, name_ptr, name_len }
}
fn opt_row_none() -> COptRow {
    COptRow { tag: 1, id: 0, name_ptr: 0, name_len: 0 }
}
fn alloc_opt_rows(rows: &[COptRow]) -> CListOptRows {
    let p = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut COptRow;
    for (index, row) in rows.iter().enumerate() {
        unsafe { p.add(index).write(*row) };
    }
    CListOptRows { ptr: p, len: rows.len() as i64 }
}
fn show_opt_row(r: COptRow) -> String {
    if r.tag == 0 {
        format!("s:{}:{}", r.id, take_str(r.name_ptr, r.name_len))
    } else {
        format!("n:{}", r.id == 0 && r.name_ptr == 0 && r.name_len == 0)
    }
}
fn show_opt_rows(list: CListOptRows) -> String {
    let rows = if list.len == 0 {
        vec![]
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rows.iter().map(|r| show_opt_row(*r)).collect::<Vec<_>>().join(",")
}
fn res_row_ok(id: i64, name: &str) -> CResRow {
    let (name_ptr, name_len) = alloc_str(name);
    CResRow { tag: 0, w0: id, w1: name_ptr, w2: name_len, w3: 0 }
}
fn res_row_err(id: i64, flag: bool, tag: &str) -> CResRow {
    let (tag_ptr, tag_len) = alloc_str(tag);
    CResRow { tag: 1, w0: id, w1: if flag { 1 } else { 0 }, w2: tag_ptr, w3: tag_len }
}
fn alloc_res_rows(rows: &[CResRow]) -> CListResRows {
    let p = unsafe { octo_alloc((rows.len() * 40) as i64) } as *mut CResRow;
    for (index, row) in rows.iter().enumerate() {
        unsafe { p.add(index).write(*row) };
    }
    CListResRows { ptr: p, len: rows.len() as i64 }
}
fn show_res_row(r: CResRow) -> String {
    if r.tag == 0 {
        format!("o:{}:{}:pad{}", r.w0, take_str(r.w1, r.w2), r.w3 == 0)
    } else {
        format!("e:{}:{}:{}", r.w0, if r.w1 != 0 { "T" } else { "F" }, take_str(r.w2, r.w3))
    }
}
fn show_res_rows(list: CListResRows) -> String {
    let rows = if list.len == 0 {
        vec![]
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rows.iter().map(|r| show_res_row(*r)).collect::<Vec<_>>().join(",")
}
fn alloc_nested(groups: &[&[COptRow]]) -> CListOptRowsHandle {
    let p = unsafe { octo_alloc((groups.len() * 16) as i64) } as *mut CListOptRows;
    for (index, group) in groups.iter().enumerate() {
        unsafe { p.add(index).write(alloc_opt_rows(group)) };
    }
    CListOptRowsHandle { ptr: p, len: groups.len() as i64 }
}
fn show_nested(list: CListOptRowsHandle) -> String {
    let outer = if list.len == 0 {
        vec![]
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    outer.iter().map(|g| show_opt_rows(*g)).collect::<Vec<_>>().join("|")
}
fn opt_list_some(rows: &[COptRow]) -> COptOptRows {
    COptOptRows { tag: 0, value: alloc_opt_rows(rows) }
}
fn show_opt_list(o: COptOptRows) -> String {
    if o.tag == 0 {
        format!("s:{}", show_opt_rows(o.value))
    } else {
        format!("n:len{}", o.value.len)
    }
}
fn main() {
    unsafe {
        println!("opt_echo={}", show_opt_rec(opt_echo(opt_rec_some(3, "hi"))));
        println!("opt_echo_none={}", show_opt_rec(opt_echo(opt_rec_none())));
        let (np, nl) = alloc_str("unused");
        let made_none = opt_make(-1, np, nl);
        octo_free(np as *mut u8);
        println!("opt_make_none={}", show_opt_rec(made_none));
        let (np, nl) = alloc_str("ab");
        let made = opt_make(5, np, nl);
        octo_free(np as *mut u8);
        println!("opt_make={}", show_opt_rec(made));
        println!("opt_lit={}", show_opt_rec(opt_lit()));
        println!("res_echo_ok={}", show_res_rp(res_echo(res_rp_ok(1, "xy"))));
        println!("res_echo_err={}", show_res_rp(res_echo(res_rp_err(2, false, "er"))));
        let (np, nl) = alloc_str("ab");
        let r = res_make(true, 8, np, nl);
        octo_free(np as *mut u8);
        println!("res_make_ok={}", show_res_rp(r));
        let (np, nl) = alloc_str("ab");
        let r = res_make(false, 8, np, nl);
        octo_free(np as *mut u8);
        println!("res_make_err={}", show_res_rp(r));
        let rows_in = alloc_opt_rows(&[opt_row_some(1, "ab"), opt_row_none(), opt_row_some(3, "lit")]);
        println!("opt_rows_echo={}", show_opt_rows(opt_rows_echo(rows_in)));
        println!("opt_rows_make={}", show_opt_rows(opt_rows_make()));
        let rrows_in = alloc_res_rows(&[res_row_ok(4, "mn"), res_row_err(5, false, "xy"), res_row_ok(6, "z")]);
        println!("res_rows_echo={}", show_res_rows(res_rows_echo(rrows_in)));
        println!("res_rows_make={}", show_res_rows(res_rows_make()));
        println!("mixed_echo_ok={}", show_mixed(mixed_echo(res_rs_ok(5, "ok"))));
        println!("mixed_echo_err={}", show_mixed(mixed_echo(res_rs_err(9))));
        println!("mixed_make_ok={}", show_mixed(mixed_make(true, 4)));
        println!("mixed_make_err={}", show_mixed(mixed_make(false, 7)));
        println!("rev_echo_ok={}", show_rev(rev_echo(res_pr_ok(3, true, "pk"))));
        println!("rev_echo_err={}", show_rev(rev_echo(res_pr_err_rec(8, "rr"))));
        println!("recb_echo={}", show_opt_recb(recb_opt_echo(opt_recb_some(2, 2, "bn"))));
        println!("recb_echo_none={}", show_opt_recb(recb_opt_echo(opt_recb_none())));
        println!("recb_make_t={}", show_opt_recb(recb_opt_make(true, 6)));
        println!("recb_make_f={}", show_opt_recb(recb_opt_make(false, 6)));
        let nested_in = alloc_nested(&[
            &[opt_row_some(1, "ab"), opt_row_none()],
            &[opt_row_none(), opt_row_some(2, "c")],
        ]);
        println!("nested_echo={}", show_nested(nested_rows_echo(nested_in)));
        println!("nested_make={}", show_nested(nested_rows_make()));
        println!("opt_list_echo={}", show_opt_list(opt_rows_opt_echo(opt_list_some(&[opt_row_some(8, "qr"), opt_row_none()]))));
        println!("opt_list_echo_none={}", show_opt_list(opt_rows_opt_echo(COptOptRows { tag: 1, value: CListOptRows { ptr: std::ptr::null_mut(), len: 0 } })));
        println!("opt_list_make_t={}", show_opt_list(opt_rows_opt_make(true)));
        println!("opt_list_make_f={}", show_opt_list(opt_rows_opt_make(false)));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write affine struct enum host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=affenumown", "host-owned");
    let llvm_host = compile_host("static=affenumllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "opt_echo=s:3:hi\nopt_echo_none=n:true\nopt_make_none=n:true\nopt_make=s:5:ab\nopt_lit=s:7:lit\nres_echo_ok=o:1:xy:padtrue\nres_echo_err=e:2:F:er\nres_make_ok=o:8:ab:padtrue\nres_make_err=e:8:T:ab\nopt_rows_echo=s:1:ab,n:true,s:3:lit\nopt_rows_make=s:1:ab,n:true,s:3:lit\nres_rows_echo=o:4:mn:padtrue,e:5:F:xy,o:6:z:padtrue\nres_rows_make=o:4:mn:padtrue,e:5:F:xy,o:6:z:padtrue\nmixed_echo_ok=o:5:ok\nmixed_echo_err=e:9:padtrue\nmixed_make_ok=o:4:mx\nmixed_make_err=e:7:padtrue\nrev_echo_ok=o:3:T:pk\nrev_echo_err=e:8:rr:padtrue\nrecb_echo=s:2:1:bn\nrecb_echo_none=n:true\nrecb_make_t=s:6:1:qr\nrecb_make_f=s:6:0:qr\nnested_echo=s:1:ab,n:true|n:true,s:2:c\nnested_make=s:1:ab,n:true|n:true,s:2:c\nopt_list_echo=s:s:8:qr,n:true\nopt_list_echo_none=n:len0\nopt_list_make_t=s:s:8:qr,n:true\nopt_list_make_f=n:len0\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_affine_struct_options_and_results_match_llvm() {
    let temp = TempDir::new("extern-affine-struct-enums");
    let bridge_source = temp.path().join("bridge.rs");
    let bridge_text = r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptRec { pub tag: i64, pub id: i64, pub name_ptr: i64, pub name_len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CResRP { pub tag: i64, pub w0: i64, pub w1: i64, pub w2: i64, pub w3: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptRows { pub ptr: *mut COptRec, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CResRows { pub ptr: *mut CResRP, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn alloc_bytes(bytes: &[u8]) -> (i64, i64) {
    let p = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len()) };
    }
    (p as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> Vec<u8> {
    let bytes = if ptr == 0 || len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    if ptr != 0 {
        unsafe { octo_free(ptr as *mut u8) };
    }
    bytes
}
fn wrap(data: &[u8]) -> (i64, i64) {
    let mut out = Vec::with_capacity(data.len() + 2);
    out.push(b'<');
    out.extend_from_slice(data);
    out.push(b'>');
    alloc_bytes(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_echo(x: COptRec) -> COptRec {
    if x.tag != 0 {
        return COptRec { tag: 1, id: 0, name_ptr: 0, name_len: 0 };
    }
    let data = take_bytes(x.name_ptr, x.name_len);
    let (p, l) = wrap(&data);
    COptRec { tag: 0, id: x.id + 1, name_ptr: p, name_len: l }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_make(n: i64) -> COptRec {
    if n < 0 {
        return COptRec { tag: 1, id: 0, name_ptr: 0, name_len: 0 };
    }
    let (p, l) = alloc_bytes(b"om");
    COptRec { tag: 0, id: n, name_ptr: p, name_len: l }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_echo(x: CResRP) -> CResRP {
    if x.tag == 0 {
        let data = take_bytes(x.w1, x.w2);
        let (p, l) = wrap(&data);
        CResRP { tag: 0, w0: x.w0 + 1, w1: p, w2: l, w3: 0 }
    } else {
        let data = take_bytes(x.w2, x.w3);
        let (p, l) = wrap(&data);
        let flag = if x.w1 != 0 { 0 } else { 1 };
        CResRP { tag: 1, w0: x.w0 + 1, w1: flag, w2: p, w3: l }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_make(ok: bool) -> CResRP {
    if ok {
        let (p, l) = alloc_bytes(b"rok");
        CResRP { tag: 0, w0: 3, w1: p, w2: l, w3: 0 }
    } else {
        let (p, l) = alloc_bytes(b"rer");
        CResRP { tag: 1, w0: 4, w1: 1, w2: p, w3: l }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows_echo(xs: COptRows) -> COptRows {
    let raw: Vec<COptRec> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr as *mut u8) };
    }
    let out = unsafe { octo_alloc((raw.len() * 32) as i64) } as *mut COptRec;
    for (i, row) in raw.iter().enumerate() {
        let out_row = if row.tag != 0 {
            COptRec { tag: 1, id: 0, name_ptr: 0, name_len: 0 }
        } else {
            let data = take_bytes(row.name_ptr, row.name_len);
            let (p, l) = wrap(&data);
            COptRec { tag: 0, id: row.id + 10, name_ptr: p, name_len: l }
        };
        unsafe { out.add(i).write(out_row) };
    }
    COptRows { ptr: out, len: raw.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_rows_echo(xs: CResRows) -> CResRows {
    let raw: Vec<CResRP> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr as *mut u8) };
    }
    let out = unsafe { octo_alloc((raw.len() * 40) as i64) } as *mut CResRP;
    for (i, row) in raw.iter().enumerate() {
        let out_row = if row.tag == 0 {
            let data = take_bytes(row.w1, row.w2);
            let (p, l) = wrap(&data);
            CResRP { tag: 0, w0: row.w0 + 10, w1: p, w2: l, w3: 0 }
        } else {
            let data = take_bytes(row.w2, row.w3);
            let (p, l) = wrap(&data);
            CResRP { tag: 1, w0: row.w0 + 10, w1: row.w1, w2: p, w3: l }
        };
        unsafe { out.add(i).write(out_row) };
    }
    CResRows { ptr: out, len: raw.len() as i64 }
}
"#;
    fs::write(&bridge_source, bridge_text).expect("write affine struct enum bridge");
    let bridge = temp.path().join("libocto_affine_struct_enum_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_affine_struct_enums.octo");
    fs::write(
        &source,
        r#"struct Rec:
    id: Int
    name: Str

struct Packed:
    id: Int
    flag: Bool
    tag: Str

extern "C":
    def rs_opt_echo(x: Option[Rec]) -> Option[Rec]
    def rs_opt_make(n: Int) -> Option[Rec]
    def rs_res_echo(x: Result[Rec, Packed]) -> Result[Rec, Packed]
    def rs_res_make(ok: Bool) -> Result[Rec, Packed]
    def rs_opt_rows_echo(xs: List[Option[Rec]]) -> List[Option[Rec]]
    def rs_res_rows_echo(xs: List[Result[Rec, Packed]]) -> List[Result[Rec, Packed]]

def show_opt(o: Option[Rec]):
    match o:
        case Some(r):
            print("some")
            print(r.id)
            print(r.name)
        case None:
            print("none")

def show_res(v: Result[Rec, Packed]):
    match v:
        case Ok(r):
            print("ok")
            print(r.id)
            print(r.name)
        case Err(p):
            print("err")
            print(p.id)
            if p.flag:
                print(1)
            else:
                print(0)
            print(p.tag)

def main():
    o1: Option[Rec] = rs_opt_echo(Some(Rec(2, "a" + "b")))
    show_opt(o1)
    o2: Option[Rec] = rs_opt_echo(None)
    show_opt(o2)
    o3: Option[Rec] = rs_opt_make(5)
    show_opt(o3)
    o4: Option[Rec] = rs_opt_make(-1)
    show_opt(o4)
    r1: Result[Rec, Packed] = rs_res_echo(Ok(Rec(1, "x" + "y")))
    show_res(r1)
    r2: Result[Rec, Packed] = rs_res_echo(Err(Packed(2, False, "e" + "r")))
    show_res(r2)
    r3: Result[Rec, Packed] = rs_res_make(True)
    show_res(r3)
    r4: Result[Rec, Packed] = rs_res_make(False)
    show_res(r4)
    none_row: Option[Rec] = None
    rows: List[Option[Rec]] = rs_opt_rows_echo([Some(Rec(1, "p" + "q")), none_row])
    print(len(rows))
    for i in 0..len(rows):
        row: Option[Rec] = rows[i].clone()
        show_opt(row)
    res_rows: List[Result[Rec, Packed]] = rs_res_rows_echo([Ok(Rec(3, "m" + "n")), Err(Packed(4, True, "k"))])
    print(len(res_rows))
    for i in 0..len(res_rows):
        rrow: Result[Rec, Packed] = res_rows[i].clone()
        show_res(rrow)
"#,
    )
    .expect("write extern affine struct enum fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "some\n3\n<ab>\nnone\nsome\n5\nom\nnone\nok\n2\n<xy>\nerr\n3\n1\n<er>\nok\n3\nrok\nerr\n4\n1\nrer\n2\nsome\n11\n<pq>\nnone\n2\nok\n13\n<mn>\nerr\n14\n1\n<k>\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_extern_c_affine_user_enums_match_llvm() {
    let temp = TempDir::new("extern-affine-user-enums");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CEnumAffine { pub tag: i64, pub payload: i64, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn alloc_bytes(bytes: &[u8]) -> (i64, i64) {
    let p = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len()) };
    }
    (p as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> Vec<u8> {
    if ptr == 0 || len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    }
}
fn free_str(row: &CEnumAffine) {
    if (row.tag == 3 || row.tag == 4) && row.payload != 0 {
        unsafe { octo_free(row.payload as *mut u8) };
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_msg_next(x: CEnumAffine) -> CEnumAffine {
    match x.tag {
        0 => CEnumAffine { tag: 1, payload: 7, len: 0 },
        1 => CEnumAffine {
            tag: 2,
            payload: if x.payload > 0 { 5 } else { 0 },
            len: 0,
        },
        2 => {
            let (payload, len) = alloc_bytes(if x.payload != 0 { b"Y!" } else { b"N" });
            CEnumAffine { tag: 3, payload, len }
        }
        3 => {
            let data = take_bytes(x.payload, x.len);
            free_str(&x);
            let mut out = Vec::with_capacity(data.len() + 2);
            out.push(b'<');
            out.extend_from_slice(&data);
            out.push(b'>');
            let (payload, len) = alloc_bytes(&out);
            CEnumAffine { tag: 3, payload, len }
        }
        4 => {
            let len = x.len;
            free_str(&x);
            CEnumAffine { tag: 1, payload: len, len: 0 }
        }
        _ => {
            free_str(&x);
            CEnumAffine { tag: 0, payload: 0, len: 0 }
        }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_msg_bad_tag() -> CEnumAffine {
    let (payload, len) = alloc_bytes(b"z");
    CEnumAffine { tag: 99, payload, len }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_msg_summary(x: CEnumAffine) -> i64 {
    match x.tag {
        0 => 10,
        1 => 20 + x.payload,
        2 => 30 + i64::from(x.payload != 0),
        3 | 4 => {
            let len = x.len;
            free_str(&x);
            40 + len
        }
        _ => 50,
    }
}
"#,
    )
    .expect("write affine user enum value bridge");
    let bridge = temp.path().join("libocto_affine_user_enum_value_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_affine_user_enum_values.octo");
    fs::write(
        &source,
        r#"enum Msg:
    Blank
    Count(Int)
    Flag(Bool)
    Text(Str)
    Note(Str)

extern "C":
    def rs_msg_next(x: Msg) -> Msg
    def rs_msg_bad_tag() -> Msg
    def rs_msg_summary(x: Msg) -> Int

def show_msg(x: Msg):
    match x:
        case Msg.Blank:
            print(5)
        case Msg.Count(v):
            print(10 + v)
        case Msg.Flag(b):
            if b:
                print(21)
            else:
                print(20)
        case Msg.Text(s):
            print(30 + len(s))
            print(s)
        case Msg.Note(s):
            print(40 + len(s))
            print(s)

def main():
    print(rs_msg_summary(Msg.Blank))
    print(rs_msg_summary(Msg.Count(4)))
    print(rs_msg_summary(Msg.Flag(True)))
    print(rs_msg_summary(Msg.Text("hi" + "!")))
    print(rs_msg_summary(Msg.Note("abc" + "!")))
    show_msg(rs_msg_next(Msg.Blank))
    show_msg(rs_msg_next(Msg.Count(4)))
    show_msg(rs_msg_next(Msg.Count(0)))
    show_msg(rs_msg_next(Msg.Flag(False)))
    show_msg(rs_msg_next(Msg.Text("ab" + "c")))
    show_msg(rs_msg_next(Msg.Note("zz" + "!")))
    show_msg(rs_msg_bad_tag())
"#,
    )
    .expect("write extern affine user enum value fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "10\n24\n31\n43\n44\n17\n21\n20\n31\nN\n35\n<abc>\n13\n41\nz\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_extern_c_affine_user_enum_lists_match_llvm() {
    let temp = TempDir::new("extern-affine-user-enum-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CEnumAffine { pub tag: i64, pub payload: i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut CEnumAffine, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
struct Row { tag: i64, payload: i64, bytes: Vec<u8> }
fn read_rows(list: CList) -> Vec<Row> {
    let raw: Vec<CEnumAffine> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    raw.into_iter()
        .map(|row| {
            let bytes = if row.tag == 3 || row.tag == 4 {
                let data = if row.payload == 0 || row.len == 0 {
                    vec![]
                } else {
                    unsafe {
                        std::slice::from_raw_parts(row.payload as *const u8, row.len as usize)
                    }
                    .to_vec()
                };
                if row.payload != 0 {
                    unsafe { octo_free(row.payload as *mut u8) };
                }
                data
            } else {
                vec![]
            };
            Row {
                tag: row.tag,
                payload: row.payload,
                bytes,
            }
        })
        .collect()
}
fn write_rows(rows: &[Row]) -> CList {
    let list = unsafe { octo_alloc((rows.len() * 24) as i64) } as *mut CEnumAffine;
    for (index, row) in rows.iter().enumerate() {
        let (payload, len) = if row.tag == 3 || row.tag == 4 {
            let len = row.bytes.len();
            let ptr = if len == 0 {
                std::ptr::null_mut()
            } else {
                let p = unsafe { octo_alloc(len as i64) };
                unsafe { std::ptr::copy_nonoverlapping(row.bytes.as_ptr(), p, len) };
                p
            };
            (ptr as i64, len as i64)
        } else {
            (row.payload, 0)
        };
        unsafe {
            list.add(index).write(CEnumAffine {
                tag: row.tag,
                payload,
                len,
            })
        };
    }
    CList {
        ptr: list,
        len: rows.len() as i64,
    }
}
fn with_suffix(bytes: &[u8], suffix: &[u8]) -> Vec<u8> {
    let mut out = bytes.to_vec();
    out.extend_from_slice(suffix);
    out
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_count_msgs(xs: CList) -> i64 {
    read_rows(xs)
        .iter()
        .map(|row| match row.tag {
            0 => 1,
            1 => row.payload,
            2 => {
                if row.payload != 0 {
                    10
                } else {
                    20
                }
            }
            3 => row.bytes.len() as i64,
            4 => 100 + row.bytes.len() as i64,
            _ => 0,
        })
        .sum()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_transform(xs: CList) -> CList {
    let rows: Vec<Row> = read_rows(xs)
        .into_iter()
        .map(|row| match row.tag {
            0 => Row {
                tag: 3,
                payload: 0,
                bytes: b"b".to_vec(),
            },
            1 => Row {
                tag: 1,
                payload: row.payload + 1,
                bytes: vec![],
            },
            2 => Row {
                tag: 2,
                payload: if row.payload == 0 { 1 } else { 0 },
                bytes: vec![],
            },
            3 => Row {
                tag: 4,
                payload: 0,
                bytes: with_suffix(&row.bytes, b"!"),
            },
            4 => Row {
                tag: 3,
                payload: 0,
                bytes: with_suffix(&row.bytes, b"?"),
            },
            _ => Row {
                tag: 0,
                payload: 0,
                bytes: vec![],
            },
        })
        .collect();
    write_rows(&rows)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_make_msgs() -> CList {
    write_rows(&[
        Row {
            tag: 3,
            payload: 0,
            bytes: b"zz".to_vec(),
        },
        Row {
            tag: 4,
            payload: 0,
            bytes: b"q".to_vec(),
        },
        Row {
            tag: 1,
            payload: 9,
            bytes: vec![],
        },
        Row {
            tag: 2,
            payload: 0,
            bytes: vec![],
        },
        Row {
            tag: 0,
            payload: 0,
            bytes: vec![],
        },
    ])
}
"#,
    )
    .expect("write affine user enum list bridge");
    let bridge = temp.path().join("libocto_affine_user_enum_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_affine_user_enums.octo");
    fs::write(
        &source,
        r#"enum Msg:
    Blank
    Count(Int)
    Flag(Bool)
    Text(Str)
    Note(Str)

extern "C":
    def rs_count_msgs(xs: List[Msg]) -> Int
    def rs_transform(xs: List[Msg]) -> List[Msg]
    def rs_make_msgs() -> List[Msg]

def show_msgs(xs: List[Msg]):
    print(len(xs))
    for i in 0..len(xs):
        match xs[i].clone():
            case Msg.Blank:
                print(0)
            case Msg.Count(v):
                print(100 + v)
            case Msg.Flag(b):
                if b:
                    print(201)
                else:
                    print(200)
            case Msg.Text(s):
                print(300 + len(s))
                print(s)
            case Msg.Note(s):
                print(400 + len(s))
                print(s)

def main():
    xs: List[Msg] = [Msg.Blank, Msg.Text("hi" + "!"), Msg.Count(4), Msg.Flag(True), Msg.Note("lit")]
    print(rs_count_msgs(xs.clone()))
    ys: List[Msg] = rs_transform(xs)
    show_msgs(ys)
    zs: List[Msg] = rs_make_msgs()
    show_msgs(zs)
"#,
    )
    .expect("write extern affine user enum list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected =
        "121\n5\n301\nb\n404\nhi!!\n105\n200\n304\nlit?\n5\n302\nzz\n401\nq\n109\n200\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_struct_values() {
    let temp = TempDir::new("library-scalar-structs");
    let source = temp.path().join("owned_scalar_struct_values.octo");
    fs::write(
        &source,
        r#"struct Point:
    x: Int
    y: Bool

struct Flag:
    on: Bool

export "C" def echo_point(p: Point) -> Point:
    return p

export "C" def make_point() -> Point:
    return Point(7, True)

export "C" def next_point(p: Point) -> Point:
    if p.y:
        return Point(p.x + 1, False)
    return Point(p.x + 1, True)

export "C" def echo_flag(f: Flag) -> Flag:
    return f
"#,
    )
    .expect("write scalar struct value library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libstructown.a");
    let llvm_archive = temp.path().join("libstructllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CPoint { x: i64, y: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CFlag { on: i64, pad: i64 }
unsafe extern "C" {
    fn echo_point(p: CPoint) -> CPoint;
    fn make_point() -> CPoint;
    fn next_point(p: CPoint) -> CPoint;
    fn echo_flag(f: CFlag) -> CFlag;
    fn octo_runtime_finish();
}
fn main() {
    unsafe {
        let a = echo_point(CPoint { x: 42, y: 9 });
        println!("echo_true={},{}", a.x, a.y);
        let b = echo_point(CPoint { x: -3, y: 0 });
        println!("echo_false={},{}", b.x, b.y);
        let c = make_point();
        println!("make={},{}", c.x, c.y);
        let d = next_point(CPoint { x: 1, y: 10 });
        println!("next_true={},{}", d.x, d.y);
        let e = next_point(CPoint { x: 0, y: 0 });
        println!("next_false={},{}", e.x, e.y);
        let f = echo_flag(CFlag { on: 7, pad: 99 });
        println!("flag_true={},{}", f.on, f.pad);
        let g = echo_flag(CFlag { on: 0, pad: 99 });
        println!("flag_false={},{}", g.on, g.pad);
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar struct value host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=structown", "host-owned");
    let llvm_host = compile_host("static=structllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_true=42,1\necho_false=-3,0\nmake=7,1\nnext_true=2,0\nnext_false=1,1\nflag_true=1,0\nflag_false=0,0\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_struct_values_match_llvm() {
    let temp = TempDir::new("extern-scalar-structs");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPoint { pub x: i64, pub y: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CFlag { pub on: i64, pub pad: i64 }
#[unsafe(no_mangle)]
pub extern "C" fn rs_point_next(p: CPoint) -> CPoint {
    if p.y != 0 {
        CPoint { x: p.x + 1, y: 1 }
    } else {
        CPoint { x: p.x + 1, y: 0 }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_point_make() -> CPoint {
    CPoint { x: 1, y: 7 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_point_norm(p: CPoint) -> CPoint {
    if p.x != 0 {
        CPoint { x: 9, y: 0 }
    } else {
        CPoint { x: 0, y: -3 }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_flag_next(f: CFlag) -> CFlag {
    if f.on != 0 {
        CFlag { on: 0, pad: 5 }
    } else {
        CFlag { on: 3, pad: 8 }
    }
}
"#,
    )
    .expect("write scalar struct bridge");
    let bridge = temp.path().join("libocto_scalar_struct_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_struct_values.octo");
    fs::write(
        &source,
        r#"struct Point:
    x: Int
    y: Bool

struct Flag:
    on: Bool

extern "C":
    def rs_point_next(p: Point) -> Point
    def rs_point_make() -> Point
    def rs_point_norm(p: Point) -> Point
    def rs_flag_next(f: Flag) -> Flag

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def main():
    a: Point = rs_point_next(Point(4, True))
    print(a.x)
    print(bit(a.y))
    b: Point = rs_point_next(Point(4, False))
    print(b.x)
    print(bit(b.y))
    c: Point = rs_point_make()
    print(c.x)
    print(bit(c.y))
    d: Point = rs_point_norm(Point(1, True))
    print(d.x)
    print(bit(d.y))
    e: Point = rs_point_norm(Point(0, True))
    print(e.x)
    print(bit(e.y))
    f: Flag = rs_flag_next(Flag(True))
    print(bit(f.on))
    g: Flag = rs_flag_next(Flag(False))
    print(bit(g.on))
"#,
    )
    .expect("write extern scalar struct fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "5\n1\n5\n0\n1\n1\n9\n0\n0\n1\n0\n1\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_tuple_values() {
    let temp = TempDir::new("library-scalar-tuples");
    let source = temp.path().join("owned_scalar_tuple_values.octo");
    fs::write(
        &source,
        r#"export "C" def echo_pair(x: (Int, Bool)) -> (Int, Bool):
    return x

export "C" def make_pair() -> (Bool, Int):
    return (True, 7)

export "C" def next_pair(x: (Bool, Int)) -> (Int, Bool):
    if x.0:
        return (x.1 + 1, False)
    return (x.1 + 1, True)

export "C" def normalize_pair(x: (Bool, Bool)) -> (Bool, Bool):
    return x
"#,
    )
    .expect("write scalar tuple value library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libtupleown.a");
    let llvm_archive = temp.path().join("libtuplellvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CTuple2 { a: i64, b: i64 }
unsafe extern "C" {
    fn echo_pair(x: CTuple2) -> CTuple2;
    fn make_pair() -> CTuple2;
    fn next_pair(x: CTuple2) -> CTuple2;
    fn normalize_pair(x: CTuple2) -> CTuple2;
    fn octo_runtime_finish();
}
fn show(label: &str, value: CTuple2) {
    println!("{label}={},{}", value.a, value.b);
}
fn main() {
    unsafe {
        show("echo_true", echo_pair(CTuple2 { a: 42, b: 9 }));
        show("echo_false", echo_pair(CTuple2 { a: -3, b: 0 }));
        show("make", make_pair());
        show("next_true", next_pair(CTuple2 { a: 1, b: 10 }));
        show("next_false", next_pair(CTuple2 { a: 0, b: 3 }));
        show("norm", normalize_pair(CTuple2 { a: 5, b: 0 }));
        show("norm_b", normalize_pair(CTuple2 { a: 0, b: -3 }));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar tuple value host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=tupleown", "host-owned");
    let llvm_host = compile_host("static=tuplellvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_true=42,1\necho_false=-3,0\nmake=1,7\nnext_true=11,0\nnext_false=4,1\nnorm=1,0\nnorm_b=0,1\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_tuple_values_match_llvm() {
    let temp = TempDir::new("extern-scalar-tuples");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTuple2 { pub a: i64, pub b: i64 }
#[unsafe(no_mangle)]
pub extern "C" fn rs_pair_next(x: CTuple2) -> CTuple2 {
    if x.b != 0 {
        CTuple2 { a: x.a + 1, b: 1 }
    } else {
        CTuple2 { a: x.a + 1, b: 0 }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_pair_make() -> CTuple2 {
    CTuple2 { a: 1, b: 7 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_pair_norm(x: CTuple2) -> CTuple2 {
    if x.a != 0 {
        CTuple2 { a: 9, b: 0 }
    } else {
        CTuple2 { a: 0, b: -3 }
    }
}
"#,
    )
    .expect("write scalar tuple bridge");
    let bridge = temp.path().join("libocto_scalar_tuple_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_tuple_values.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_pair_next(x: (Int, Bool)) -> (Bool, Int)
    def rs_pair_make() -> (Bool, Int)
    def rs_pair_norm(x: (Bool, Bool)) -> (Bool, Bool)

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def main():
    a: (Bool, Int) = rs_pair_next((4, True))
    print(bit(a.0))
    print(a.1)
    b: (Bool, Int) = rs_pair_next((4, False))
    print(bit(b.0))
    print(b.1)
    c: (Bool, Int) = rs_pair_make()
    print(bit(c.0))
    print(c.1)
    d: (Bool, Bool) = rs_pair_norm((True, False))
    print(bit(d.0))
    print(bit(d.1))
    e: (Bool, Bool) = rs_pair_norm((False, True))
    print(bit(e.0))
    print(bit(e.1))
"#,
    )
    .expect("write extern scalar tuple fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "1\n1\n1\n0\n1\n7\n1\n0\n0\n1\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_tuple_lists() {
    let temp = TempDir::new("library-scalar-tuple-lists");
    let source = temp.path().join("owned_scalar_tuple_lists.octo");
    fs::write(
        &source,
        r#"export "C" def echo_pairs(xs: List[(Int, Bool)]) -> List[(Int, Bool)]:
    return xs

export "C" def echo_bools(xs: List[(Bool, Bool)]) -> List[(Bool, Bool)]:
    return xs

export "C" def make_pairs() -> List[(Bool, Int)]:
    return [(True, 7), (False, 2)]

export "C" def echo_nested(xs: List[List[(Int, Bool)]]) -> List[List[(Int, Bool)]]:
    return xs
"#,
    )
    .expect("write scalar tuple list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libtuplelistown.a");
    let llvm_archive = temp.path().join("libtuplelistllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CTuple2 { a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_pairs(xs: CList) -> CList;
    fn echo_bools(xs: CList) -> CList;
    fn make_pairs() -> CList;
    fn echo_nested(xs: CList) -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_rows(rows: &[[i64; 2]]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 16) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * 16) as *mut CTuple2).write(CTuple2 { a: row[0], b: row[1] })
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn take_rows(list: CList) -> Vec<[i64; 2]> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CTuple2, list.len as usize) }
            .iter()
            .map(|row| [row.a, row.b])
            .collect()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn show(rows: &[[i64; 2]]) -> String {
    rows.iter()
        .map(|row| format!("[{},{}]", row[0], row[1]))
        .collect::<Vec<_>>()
        .join(";")
}
fn alloc_nested(groups: &[&[[i64; 2]]]) -> CList {
    let ptr = unsafe { octo_alloc((groups.len() * 16) as i64) };
    for (index, group) in groups.iter().enumerate() {
        let inner = alloc_rows(group);
        unsafe { (ptr.add(index * 16) as *mut CList).write(inner) };
    }
    CList { ptr, len: groups.len() as i64 }
}
fn take_nested(list: CList) -> String {
    let groups = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CList, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    groups
        .iter()
        .map(|group| format!("{}:{}", group.len, show(&take_rows(*group))))
        .collect::<Vec<_>>()
        .join("|")
}
fn main() {
    unsafe {
        println!("pairs={}", show(&take_rows(echo_pairs(alloc_rows(&[[4, 7], [-5, 0]])))));
        println!("bools={}", show(&take_rows(echo_bools(alloc_rows(&[[0, -2], [3, 0]])))));
        println!("make={}", show(&take_rows(make_pairs())));
        println!(
            "nested={}",
            take_nested(echo_nested(alloc_nested(&[
                &[[1, 9], [0, 0]],
                &[[5, 0]]
            ])))
        );
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar tuple list host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=tuplelistown", "host-owned");
    let llvm_host = compile_host("static=tuplelistllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected =
        "pairs=[4,1];[-5,0]\nbools=[0,1];[1,0]\nmake=[1,7];[0,2]\nnested=2:[1,1];[0,0]|1:[5,0]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_tuple_lists_match_llvm() {
    let temp = TempDir::new("extern-scalar-tuple-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTuple2 { pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut CTuple2, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn read_rows(list: CList) -> Vec<CTuple2> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rows
}
fn write_rows(rows: &[CTuple2]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 16) as i64) } as *mut CTuple2;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_pairs_next(xs: CList) -> CList {
    let out: Vec<CTuple2> = read_rows(xs)
        .into_iter()
        .map(|row| CTuple2 {
            a: if row.b != 0 { 1 } else { 0 },
            b: row.a + 1,
        })
        .collect();
    write_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_pairs_norm(xs: CList) -> CList {
    let out: Vec<CTuple2> = read_rows(xs)
        .into_iter()
        .map(|row| CTuple2 {
            a: if row.a != 0 { 7 } else { 0 },
            b: if row.b != 0 { 0 } else { -3 },
        })
        .collect();
    write_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_pairs_make() -> CList {
    write_rows(&[
        CTuple2 { a: 9, b: 2 },
        CTuple2 { a: 3, b: 0 },
    ])
}
"#,
    )
    .expect("write scalar tuple list bridge");
    let bridge = temp.path().join("libocto_scalar_tuple_list_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_tuple_lists.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_pairs_next(xs: List[(Int, Bool)]) -> List[(Bool, Int)]
    def rs_pairs_norm(xs: List[(Bool, Bool)]) -> List[(Bool, Bool)]
    def rs_pairs_make() -> List[(Int, Bool)]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def main():
    ys: List[(Bool, Int)] = rs_pairs_next([(4, True), (-2, False)])
    for i in 0..len(ys):
        print(bit(ys[i].0))
        print(ys[i].1)
    ns: List[(Bool, Bool)] = rs_pairs_norm([(True, True), (False, False)])
    for i in 0..len(ns):
        print(bit(ns[i].0))
        print(bit(ns[i].1))
    ms: List[(Int, Bool)] = rs_pairs_make()
    for i in 0..len(ms):
        print(ms[i].0)
        print(bit(ms[i].1))
"#,
    )
    .expect("write extern scalar tuple list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "1\n5\n0\n-1\n1\n0\n0\n1\n9\n1\n3\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}
#[test]
fn owned_library_exports_scalar_vector_values_and_lists() {
    let temp = TempDir::new("library-scalar-vectors");
    let source = temp.path().join("owned_scalar_vector_values.octo");
    fs::write(
        &source,
        r#"def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

export "C" def echo_v1(x: Vector[Int, 1]) -> Vector[Int, 1]:
    return x

export "C" def echo_v2(x: Vector[Bool, 2]) -> Vector[Bool, 2]:
    return x

export "C" def make_v4() -> Vector[Int, 4]:
    return [10, 20, 30, 40]

export "C" def sum_v4(x: Vector[Int, 4]) -> Int:
    return x.lane(0) + x.lane(1) + x.lane(2) + x.lane(3)

export "C" def count_b4(x: Vector[Bool, 4]) -> Int:
    return bit(x.lane(0)) + bit(x.lane(1)) + bit(x.lane(2)) + bit(x.lane(3))

export "C" def make_b4() -> Vector[Bool, 4]:
    return [True, False, True, False]

export "C" def echo_v3_list(xs: List[Vector[Int, 3]]) -> List[Vector[Int, 3]]:
    return xs

export "C" def make_b2_list() -> List[Vector[Bool, 2]]:
    return [[True, False], [False, True]]
"#,
    )
    .expect("write scalar vector value library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libvecown.a");
    let llvm_archive = temp.path().join("libvecllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CVector1 { a: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CVector2 { a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CVector3 { a: i64, b: i64, c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CVector4 { a: i64, b: i64, c: i64, d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_v1(x: CVector1) -> CVector1;
    fn echo_v2(x: CVector2) -> CVector2;
    fn make_v4() -> CVector4;
    fn sum_v4(x: CVector4) -> i64;
    fn count_b4(x: CVector4) -> i64;
    fn make_b4() -> CVector4;
    fn echo_v3_list(xs: CList) -> CList;
    fn make_b2_list() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_rows<T: Copy>(rows: &[T]) -> CList {
    let size = std::mem::size_of::<T>() * rows.len();
    let ptr = unsafe { octo_alloc(size as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<T>()) as *mut T).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn take_rows<T: Copy>(list: CList) -> Vec<T> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const T, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn show_v4(v: CVector4) -> String { format!("{},{},{},{}", v.a, v.b, v.c, v.d) }
fn main() {
    unsafe {
        println!("echo_v1={}", echo_v1(CVector1 { a: 7 }).a);
        let v2 = echo_v2(CVector2 { a: 5, b: -2 });
        println!("echo_v2={},{}", v2.a, v2.b);
        println!("make_v4={}", show_v4(make_v4()));
        println!("sum_v4={}", sum_v4(CVector4 { a: 10, b: 20, c: 30, d: 40 }));
        println!("count_b4={}", count_b4(CVector4 { a: 5, b: 0, c: -2, d: 1 }));
        println!("make_b4={}", show_v4(make_b4()));
        let v3s = take_rows::<CVector3>(echo_v3_list(alloc_rows(&[
            CVector3 { a: 1, b: 2, c: 3 },
            CVector3 { a: 4, b: 5, c: 6 },
        ])));
        println!(
            "v3_list={}:{}",
            v3s.len(),
            v3s.iter()
                .map(|v| format!("[{},{},{}]", v.a, v.b, v.c))
                .collect::<Vec<_>>()
                .join(";")
        );
        let b2s = take_rows::<CVector2>(make_b2_list());
        println!(
            "b2_list={}:{}",
            b2s.len(),
            b2s.iter()
                .map(|v| format!("[{},{}]", v.a, v.b))
                .collect::<Vec<_>>()
                .join(";")
        );
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar vector value host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=vecown", "host-owned");
    let llvm_host = compile_host("static=vecllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_v1=7\necho_v2=1,1\nmake_v4=10,20,30,40\nsum_v4=100\ncount_b4=3\nmake_b4=1,0,1,0\nv3_list=2:[1,2,3];[4,5,6]\nb2_list=2:[1,0];[0,1]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_vector_values_and_lists_match_llvm() {
    let temp = TempDir::new("extern-scalar-vectors");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CVector1 { pub a: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CVector2 { pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CVector3 { pub a: i64, pub b: i64, pub c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CVector4 { pub a: i64, pub b: i64, pub c: i64, pub d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_v1_next(x: CVector1) -> CVector1 {
    CVector1 { a: x.a + 1 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_v2_bool(x: CVector2) -> CVector2 {
    CVector2 {
        a: if x.a != 0 { 7 } else { 0 },
        b: if x.b != 0 { -3 } else { 0 },
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_v4_sum(x: CVector4) -> i64 {
    x.a + 2 * x.b + 3 * x.c + 4 * x.d
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_v4_make() -> CVector4 {
    CVector4 { a: 3, b: 1, c: 4, d: 1 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_b4_make() -> CVector4 {
    CVector4 { a: 2, b: 0, c: -5, d: 1 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_v3_list_echo(xs: CList) -> CList {
    xs
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_b2_list_make() -> CList {
    let rows = [CVector2 { a: 2, b: 0 }, CVector2 { a: -1, b: 3 }];
    let ptr = unsafe { octo_alloc((rows.len() * 16) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * 16) as *mut CVector2).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
"#,
    )
    .expect("write scalar vector bridge");
    let bridge = temp.path().join("libocto_scalar_vector_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_vector_values.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_v1_next(x: Vector[Int, 1]) -> Vector[Int, 1]
    def rs_v2_bool(x: Vector[Bool, 2]) -> Vector[Bool, 2]
    def rs_v4_sum(x: Vector[Int, 4]) -> Int
    def rs_v4_make() -> Vector[Int, 4]
    def rs_b4_make() -> Vector[Bool, 4]
    def rs_v3_list_echo(xs: List[Vector[Int, 3]]) -> List[Vector[Int, 3]]
    def rs_b2_list_make() -> List[Vector[Bool, 2]]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def main():
    a: Vector[Int, 1] = rs_v1_next([41])
    print(a.lane(0))
    b: Vector[Bool, 2] = rs_v2_bool([True, False])
    print(bit(b.lane(0)))
    print(bit(b.lane(1)))
    print(rs_v4_sum([1, 2, 3, 4]))
    c: Vector[Int, 4] = rs_v4_make()
    print(c.lane(0))
    print(c.lane(1))
    print(c.lane(2))
    print(c.lane(3))
    d: Vector[Bool, 4] = rs_b4_make()
    print(bit(d.lane(0)))
    print(bit(d.lane(1)))
    print(bit(d.lane(2)))
    print(bit(d.lane(3)))
    xs: List[Vector[Int, 3]] = [[1, 2, 3], [4, 5, 6]]
    ys: List[Vector[Int, 3]] = rs_v3_list_echo(xs)
    print(len(ys))
    for i in 0..len(ys):
        print(ys[i].lane(0))
        print(ys[i].lane(1))
        print(ys[i].lane(2))
    bs: List[Vector[Bool, 2]] = rs_b2_list_make()
    print(len(bs))
    for i in 0..len(bs):
        print(bit(bs[i].lane(0)))
        print(bit(bs[i].lane(1)))
"#,
    )
    .expect("write extern scalar vector fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "42\n1\n0\n30\n3\n1\n4\n1\n1\n0\n1\n1\n2\n1\n2\n3\n4\n5\n6\n2\n1\n0\n1\n1\n";
    assert_eq!(stdout(&llvm_run), expected);
}
#[test]
fn owned_library_exports_scalar_tuple_options_and_results() {
    let temp = TempDir::new("library-scalar-tuple-options");
    let source = temp.path().join("owned_scalar_tuple_options.octo");
    fs::write(
        &source,
        r#"export "C" def echo_opt(x: Option[(Int, Bool)]) -> Option[(Int, Bool)]:
    return x

export "C" def make_opt() -> Option[(Bool, Int)]:
    return Some((True, 7))

export "C" def make_none() -> Option[(Bool, Bool)]:
    return None

export "C" def next_opt(x: Option[(Bool, Int)]) -> Option[(Int, Bool)]:
    match x:
        case Some(p):
            if p.0:
                return Some((p.1 + 1, False))
            return Some((p.1 + 1, True))
        case None:
            return None

export "C" def echo_res(x: Result[(Int, Bool), (Bool, Int)]) -> Result[(Int, Bool), (Bool, Int)]:
    return x

export "C" def make_res() -> Result[(Bool, Int), (Int, Bool)]:
    return Err((5, True))

export "C" def flip_res(x: Result[(Bool, Int), (Int, Bool)]) -> Result[(Int, Bool), (Bool, Int)]:
    match x:
        case Ok(p):
            return Err((p.0, p.1))
        case Err(q):
            return Ok((q.0, q.1))
"#,
    )
    .expect("write scalar tuple option/result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libtupleoptown.a");
    let llvm_archive = temp.path().join("libtupleoptllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CTuple2 { a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CMono { tag: i64, payload: CTuple2 }
unsafe extern "C" {
    fn echo_opt(x: CMono) -> CMono;
    fn make_opt() -> CMono;
    fn make_none() -> CMono;
    fn next_opt(x: CMono) -> CMono;
    fn echo_res(x: CMono) -> CMono;
    fn make_res() -> CMono;
    fn flip_res(x: CMono) -> CMono;
    fn octo_runtime_finish();
}
fn show(label: &str, value: CMono) {
    println!("{label}={}:[{},{}]", value.tag, value.payload.a, value.payload.b);
}
fn main() {
    unsafe {
        show("echo_opt_some", echo_opt(CMono { tag: 0, payload: CTuple2 { a: 42, b: 9 } }));
        show("echo_opt_none", echo_opt(CMono { tag: 7, payload: CTuple2 { a: 3, b: 5 } }));
        show("make_opt", make_opt());
        show("make_none", make_none());
        show("next_opt_true", next_opt(CMono { tag: 0, payload: CTuple2 { a: 1, b: 10 } }));
        show("next_opt_false", next_opt(CMono { tag: 0, payload: CTuple2 { a: 0, b: 3 } }));
        show("next_opt_none", next_opt(CMono { tag: 3, payload: CTuple2 { a: 1, b: 1 } }));
        show("echo_res_ok", echo_res(CMono { tag: 0, payload: CTuple2 { a: 5, b: 0 } }));
        show("echo_res_err", echo_res(CMono { tag: 4, payload: CTuple2 { a: 0, b: -3 } }));
        show("make_res", make_res());
        show("flip_res_ok", flip_res(CMono { tag: 0, payload: CTuple2 { a: 1, b: 0 } }));
        show("flip_res_err", flip_res(CMono { tag: 1, payload: CTuple2 { a: 8, b: 2 } }));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar tuple option/result host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=tupleoptown", "host-owned");
    let llvm_host = compile_host("static=tupleoptllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_opt_some=0:[42,1]\necho_opt_none=1:[0,0]\nmake_opt=0:[1,7]\nmake_none=1:[0,0]\nnext_opt_true=0:[11,0]\nnext_opt_false=0:[4,1]\nnext_opt_none=1:[0,0]\necho_res_ok=0:[5,0]\necho_res_err=1:[0,-3]\nmake_res=1:[5,1]\nflip_res_ok=1:[1,0]\nflip_res_err=0:[8,1]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_tuple_options_and_results_match_llvm() {
    let temp = TempDir::new("extern-scalar-tuple-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTuple2 { pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMono { pub tag: i64, pub payload: CTuple2 }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_next(x: CMono) -> CMono {
    if x.tag != 0 {
        return CMono { tag: 2, payload: CTuple2 { a: 99, b: 99 } };
    }
    CMono {
        tag: 0,
        payload: CTuple2 { a: if x.payload.b != 0 { 1 } else { 0 }, b: x.payload.a + 1 },
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_make() -> CMono {
    CMono { tag: 0, payload: CTuple2 { a: 5, b: 1 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_none() -> CMono {
    CMono { tag: 9, payload: CTuple2 { a: 4, b: 8 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_make(which: i64) -> CMono {
    if which == 0 {
        CMono { tag: 0, payload: CTuple2 { a: 7, b: 0 } }
    } else {
        CMono { tag: 8, payload: CTuple2 { a: 1, b: 3 } }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_swap(x: CMono) -> CMono {
    if x.tag == 0 {
        CMono { tag: 1, payload: CTuple2 { a: if x.payload.b != 0 { 1 } else { 0 }, b: x.payload.a + 10 } }
    } else {
        CMono { tag: 0, payload: CTuple2 { a: x.payload.b * 2, b: if x.payload.a != 0 { 1 } else { 0 } } }
    }
}
"#,
    )
    .expect("write scalar tuple option/result bridge");
    let bridge = temp.path().join("libocto_scalar_tuple_option_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_tuple_options.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt_next(x: Option[(Bool, Int)]) -> Option[(Int, Bool)]
    def rs_opt_make() -> Option[(Bool, Int)]
    def rs_opt_none() -> Option[(Bool, Bool)]
    def rs_res_make(which: Int) -> Result[(Int, Bool), (Bool, Int)]
    def rs_res_swap(x: Result[(Bool, Int), (Int, Bool)]) -> Result[(Int, Bool), (Bool, Int)]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def main():
    a: Option[(Int, Bool)] = rs_opt_next(Some((True, 4)))
    match a:
        case Some(p):
            print(p.0)
            print(bit(p.1))
        case None:
            print(-1)
    b: Option[(Int, Bool)] = rs_opt_next(Some((False, 6)))
    match b:
        case Some(p):
            print(p.0)
            print(bit(p.1))
        case None:
            print(-2)
    c: Option[(Int, Bool)] = rs_opt_next(None)
    match c:
        case Some(p):
            print(p.0)
        case None:
            print(-3)
    d: Option[(Bool, Int)] = rs_opt_make()
    match d:
        case Some(p):
            print(bit(p.0))
            print(p.1)
        case None:
            print(-4)
    match rs_opt_none():
        case Some(p):
            print(bit(p.0))
        case None:
            print(-5)
    r0: Result[(Int, Bool), (Bool, Int)] = rs_res_make(0)
    match r0:
        case Ok(p):
            print(p.0)
            print(bit(p.1))
        case Err(q):
            print(-6)
    r1: Result[(Int, Bool), (Bool, Int)] = rs_res_make(1)
    match r1:
        case Ok(p):
            print(-7)
        case Err(q):
            print(bit(q.0))
            print(q.1)
    s0: Result[(Int, Bool), (Bool, Int)] = rs_res_swap(Ok((True, 3)))
    match s0:
        case Ok(p):
            print(p.0)
            print(bit(p.1))
        case Err(q):
            print(bit(q.0))
            print(q.1)
    s1: Result[(Int, Bool), (Bool, Int)] = rs_res_swap(Err((2, True)))
    match s1:
        case Ok(p):
            print(p.0)
            print(bit(p.1))
        case Err(q):
            print(-8)
"#,
    )
    .expect("write extern scalar tuple option/result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "1\n1\n1\n1\n-3\n1\n1\n-5\n7\n0\n1\n3\n1\n11\n2\n1\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_tuple_enum_lists() {
    let temp = TempDir::new("library-scalar-tuple-enum-lists");
    let source = temp.path().join("owned_scalar_tuple_enum_lists.octo");
    fs::write(
        &source,
        r#"export "C" def echo_opt_rows(xs: List[Option[(Int, Bool)]]) -> List[Option[(Int, Bool)]]:
    return xs

export "C" def make_opt_rows() -> List[Option[(Bool, Int)]]:
    rows: List[Option[(Bool, Int)]] = [Some((True, 7)), None]
    return rows

export "C" def echo_res_rows(xs: List[Result[(Int, Bool), (Bool, Int)]]) -> List[Result[(Int, Bool), (Bool, Int)]]:
    return xs

export "C" def make_res_rows() -> List[Result[(Bool, Int), (Int, Bool)]]:
    rows: List[Result[(Bool, Int), (Int, Bool)]] = [Ok((True, 3)), Err((5, False))]
    return rows

export "C" def echo_nested_opt_rows(xs: List[List[Option[(Int, Bool)]]]) -> List[List[Option[(Int, Bool)]]]:
    return xs

export "C" def opt_wrap_opt_rows(x: Option[List[Option[(Int, Bool)]]]) -> Option[List[Option[(Int, Bool)]]]:
    return x
"#,
    )
    .expect("write scalar tuple enum list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libtupleenumown.a");
    let llvm_archive = temp.path().join("libtupleenumllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CTuple2 { a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CMono { tag: i64, payload: CTuple2 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionList { tag: i64, list: CList }
unsafe extern "C" {
    fn echo_opt_rows(xs: CList) -> CList;
    fn make_opt_rows() -> CList;
    fn echo_res_rows(xs: CList) -> CList;
    fn make_res_rows() -> CList;
    fn echo_nested_opt_rows(xs: CList) -> CList;
    fn opt_wrap_opt_rows(x: COptionList) -> COptionList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn mono(tag: i64, a: i64, b: i64) -> CMono {
    CMono { tag, payload: CTuple2 { a, b } }
}
fn alloc_rows(rows: &[CMono]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * 24) as *mut CMono).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn take_rows(list: CList) -> Vec<CMono> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CMono, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn show(rows: &[CMono]) -> String {
    rows.iter()
        .map(|row| format!("{}:[{},{}]", row.tag, row.payload.a, row.payload.b))
        .collect::<Vec<_>>()
        .join(";")
}
fn alloc_nested(groups: &[&[CMono]]) -> CList {
    let ptr = unsafe { octo_alloc((groups.len() * 16) as i64) };
    for (index, group) in groups.iter().enumerate() {
        let inner = alloc_rows(group);
        unsafe { (ptr.add(index * 16) as *mut CList).write(inner) };
    }
    CList { ptr, len: groups.len() as i64 }
}
fn take_nested(list: CList) -> String {
    let groups = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CList, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    groups
        .iter()
        .map(|group| format!("{}:{}", group.len, show(&take_rows(*group))))
        .collect::<Vec<_>>()
        .join("|")
}
fn main() {
    unsafe {
        println!(
            "opt_echo={}",
            show(&take_rows(echo_opt_rows(alloc_rows(&[
                mono(0, 4, 9),
                mono(7, 3, 4),
                mono(0, -2, 0)
            ]))))
        );
        println!("opt_make={}", show(&take_rows(make_opt_rows())));
        println!(
            "res_echo={}",
            show(&take_rows(echo_res_rows(alloc_rows(&[
                mono(0, 1, 9),
                mono(1, 5, 0),
                mono(9, 7, 3)
            ]))))
        );
        println!("res_make={}", show(&take_rows(make_res_rows())));
        println!(
            "opt_nested={}",
            take_nested(echo_nested_opt_rows(alloc_nested(&[
                &[mono(0, 4, 1), mono(7, 1, 1)],
                &[]
            ])))
        );
        let wrapped = opt_wrap_opt_rows(COptionList {
            tag: 0,
            list: alloc_rows(&[mono(0, 8, 3), mono(1, 2, 2)]),
        });
        println!(
            "opt_wrap_some={}:{}:{}",
            wrapped.tag,
            wrapped.list.len,
            show(&take_rows(wrapped.list))
        );
        let wrapped_none = opt_wrap_opt_rows(COptionList {
            tag: 5,
            list: CList { ptr: std::ptr::null_mut(), len: 0 },
        });
        println!(
            "opt_wrap_none={}:{}:{}",
            wrapped_none.tag,
            wrapped_none.list.len,
            show(&take_rows(wrapped_none.list))
        );
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar tuple enum list host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=tupleenumown", "host-owned");
    let llvm_host = compile_host("static=tupleenumllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "opt_echo=0:[4,1];1:[0,0];0:[-2,0]\nopt_make=0:[1,7];1:[0,0]\nres_echo=0:[1,1];1:[1,0];1:[1,3]\nres_make=0:[1,3];1:[5,0]\nopt_nested=2:0:[4,1];1:[0,0]|0:\nopt_wrap_some=0:2:0:[8,1];1:[0,0]\nopt_wrap_none=1:0:\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_tuple_enum_lists_match_llvm() {
    let temp = TempDir::new("extern-scalar-tuple-enum-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTuple2 { pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMono { pub tag: i64, pub payload: CTuple2 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut CMono, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn read_rows(list: CList) -> Vec<CMono> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rows
}
fn write_rows(rows: &[CMono]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) } as *mut CMono;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows_next(xs: CList) -> CList {
    let out: Vec<CMono> = read_rows(xs)
        .into_iter()
        .map(|row| {
            if row.tag != 0 {
                CMono { tag: 1, payload: CTuple2 { a: 0, b: 0 } }
            } else {
                CMono {
                    tag: 0,
                    payload: CTuple2 {
                        a: if row.payload.b != 0 { 1 } else { 0 },
                        b: row.payload.a + 1,
                    },
                }
            }
        })
        .collect();
    write_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows_norm(xs: CList) -> CList {
    let _ = read_rows(xs);
    write_rows(&[
        CMono { tag: 0, payload: CTuple2 { a: 11, b: 5 } },
        CMono { tag: 3, payload: CTuple2 { a: 7, b: 2 } },
    ])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_rows_make() -> CList {
    write_rows(&[
        CMono { tag: 0, payload: CTuple2 { a: 3, b: 7 } },
        CMono { tag: 5, payload: CTuple2 { a: 1, b: 4 } },
    ])
}
"#,
    )
    .expect("write scalar tuple enum list bridge");
    let bridge = temp.path().join("libocto_scalar_tuple_enum_list_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_tuple_enum_lists.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt_rows_next(xs: List[Option[(Int, Bool)]]) -> List[Option[(Bool, Int)]]
    def rs_opt_rows_norm(xs: List[Option[(Int, Bool)]]) -> List[Option[(Int, Bool)]]
    def rs_res_rows_make() -> List[Result[(Int, Bool), (Bool, Int)]]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def main():
    ys: List[Option[(Bool, Int)]] = rs_opt_rows_next([Some((4, True)), None])
    for i in 0..len(ys):
        match ys[i]:
            case Some(p):
                print(bit(p.0))
                print(p.1)
            case None:
                print(-1)
    ns: List[Option[(Int, Bool)]] = rs_opt_rows_norm([Some((1, False))])
    for i in 0..len(ns):
        match ns[i]:
            case Some(p):
                print(p.0)
                print(bit(p.1))
            case None:
                print(-2)
    rs: List[Result[(Int, Bool), (Bool, Int)]] = rs_res_rows_make()
    for i in 0..len(rs):
        match rs[i]:
            case Ok(p):
                print(p.0)
                print(bit(p.1))
            case Err(q):
                print(bit(q.0))
                print(q.1)
"#,
    )
    .expect("write extern scalar tuple enum list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "1\n5\n-1\n11\n1\n-2\n3\n1\n1\n4\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_struct_lists() {
    let temp = TempDir::new("library-scalar-struct-lists");
    let source = temp.path().join("owned_scalar_struct_lists.octo");
    fs::write(
        &source,
        r#"struct Point:
    x: Int
    y: Bool

struct Flag:
    on: Bool

export "C" def echo_points(xs: List[Point]) -> List[Point]:
    return xs

export "C" def echo_flags(xs: List[Flag]) -> List[Flag]:
    return xs

export "C" def make_points() -> List[Point]:
    return [Point(4, True), Point(-2, False)]

export "C" def echo_nested(xs: List[List[Point]]) -> List[List[Point]]:
    return xs

export "C" def opt_points(x: Option[List[Point]]) -> Option[List[Point]]:
    return x
"#,
    )
    .expect("write scalar struct list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libstructlistown.a");
    let llvm_archive = temp.path().join("libstructlistllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CStruct2 { a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionList { tag: i64, list: CList }
unsafe extern "C" {
    fn echo_points(xs: CList) -> CList;
    fn echo_flags(xs: CList) -> CList;
    fn make_points() -> CList;
    fn echo_nested(xs: CList) -> CList;
    fn opt_points(x: COptionList) -> COptionList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_rows(rows: &[[i64; 2]]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 16) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * 16) as *mut CStruct2).write(CStruct2 { a: row[0], b: row[1] })
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn take_rows(list: CList) -> Vec<[i64; 2]> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CStruct2, list.len as usize) }
            .iter()
            .map(|row| [row.a, row.b])
            .collect()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn show(rows: &[[i64; 2]]) -> String {
    rows.iter()
        .map(|row| format!("[{},{}]", row[0], row[1]))
        .collect::<Vec<_>>()
        .join(";")
}
fn alloc_nested(groups: &[&[[i64; 2]]]) -> CList {
    let ptr = unsafe { octo_alloc((groups.len() * 16) as i64) };
    for (index, group) in groups.iter().enumerate() {
        let inner = alloc_rows(group);
        unsafe { (ptr.add(index * 16) as *mut CList).write(inner) };
    }
    CList { ptr, len: groups.len() as i64 }
}
fn take_nested(list: CList) -> String {
    let groups = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CList, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    groups
        .iter()
        .map(|group| format!("{}:{}", group.len, show(&take_rows(*group))))
        .collect::<Vec<_>>()
        .join("|")
}
fn main() {
    unsafe {
        println!("points={}", show(&take_rows(echo_points(alloc_rows(&[[4, 7], [-2, 0]])))));
        println!("flags={}", show(&take_rows(echo_flags(alloc_rows(&[[7, 0], [0, -3]])))));
        println!("make={}", show(&take_rows(make_points())));
        println!(
            "nested={}",
            take_nested(echo_nested(alloc_nested(&[
                &[[1, 9], [0, 0]],
                &[[5, 0]]
            ])))
        );
        let wrapped = opt_points(COptionList {
            tag: 0,
            list: alloc_rows(&[[8, 3], [2, 0]]),
        });
        println!("opt_some={}:{}:{}", wrapped.tag, wrapped.list.len, show(&take_rows(wrapped.list)));
        let wrapped_none = opt_points(COptionList {
            tag: 5,
            list: CList { ptr: std::ptr::null_mut(), len: 0 },
        });
        println!("opt_none={}:{}:{}", wrapped_none.tag, wrapped_none.list.len, show(&take_rows(wrapped_none.list)));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar struct list host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=structlistown", "host-owned");
    let llvm_host = compile_host("static=structlistllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "points=[4,1];[-2,0]\nflags=[1,0];[0,0]\nmake=[4,1];[-2,0]\nnested=2:[1,1];[0,0]|1:[5,0]\nopt_some=0:2:[8,1];[2,0]\nopt_none=1:0:\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_struct_lists_match_llvm() {
    let temp = TempDir::new("extern-scalar-struct-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStruct2 { pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut CStruct2, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn read_rows(list: CList) -> Vec<CStruct2> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rows
}
fn write_rows(rows: &[CStruct2]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 16) as i64) } as *mut CStruct2;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_points_next(xs: CList) -> CList {
    let out: Vec<CStruct2> = read_rows(xs)
        .into_iter()
        .map(|row| CStruct2 {
            a: if row.b == 1 { 10 } else if row.b == 0 { 20 } else { 30 },
            b: if row.a == -2 { 0 } else { row.a + 1 },
        })
        .collect();
    write_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_points_make() -> CList {
    write_rows(&[
        CStruct2 { a: 9, b: -5 },
        CStruct2 { a: 3, b: 0 },
    ])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_flags_next(xs: CList) -> CList {
    let out: Vec<CStruct2> = read_rows(xs)
        .into_iter()
        .map(|row| CStruct2 {
            a: if row.a == 1 { 0 } else if row.a == 0 { 3 } else { 9 },
            b: 77,
        })
        .collect();
    write_rows(&out)
}
"#,
    )
    .expect("write scalar struct list bridge");
    let bridge = temp.path().join("libocto_scalar_struct_list_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_struct_lists.octo");
    fs::write(
        &source,
        r#"struct Point:
    x: Int
    y: Bool

struct Flag:
    on: Bool

extern "C":
    def rs_points_next(xs: List[Point]) -> List[Point]
    def rs_points_make() -> List[Point]
    def rs_flags_next(xs: List[Flag]) -> List[Flag]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def main():
    ys: List[Point] = rs_points_next([Point(4, True), Point(-2, False)])
    for i in 0..len(ys):
        print(ys[i].x)
        print(bit(ys[i].y))
    ms: List[Point] = rs_points_make()
    for i in 0..len(ms):
        print(ms[i].x)
        print(bit(ms[i].y))
    fs: List[Flag] = rs_flags_next([Flag(True), Flag(False)])
    for i in 0..len(fs):
        print(bit(fs[i].on))
"#,
    )
    .expect("write extern scalar struct list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "10\n1\n20\n0\n9\n1\n3\n0\n0\n1\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_struct_options_and_results() {
    let temp = TempDir::new("library-scalar-struct-options");
    let source = temp.path().join("owned_scalar_struct_options.octo");
    fs::write(
        &source,
        r#"struct Point:
    x: Int
    y: Bool

struct Flag:
    on: Bool

export "C" def echo_opt(x: Option[Point]) -> Option[Point]:
    return x

export "C" def echo_flag_opt(x: Option[Flag]) -> Option[Flag]:
    return x

export "C" def make_opt() -> Option[Flag]:
    return Some(Flag(True))

export "C" def make_none() -> Option[Point]:
    none_opt: Option[Point] = None
    return none_opt

export "C" def echo_res(x: Result[Point, Flag]) -> Result[Point, Flag]:
    return x

export "C" def make_ok() -> Result[Flag, Point]:
    return Ok(Flag(False))

export "C" def make_err() -> Result[Point, Flag]:
    return Err(Flag(True))
"#,
    )
    .expect("write scalar struct option/result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libstructoptown.a");
    let llvm_archive = temp.path().join("libstructoptllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CStruct2 { a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CMono { tag: i64, payload: CStruct2 }
unsafe extern "C" {
    fn echo_opt(x: CMono) -> CMono;
    fn echo_flag_opt(x: CMono) -> CMono;
    fn make_opt() -> CMono;
    fn make_none() -> CMono;
    fn echo_res(x: CMono) -> CMono;
    fn make_ok() -> CMono;
    fn make_err() -> CMono;
    fn octo_runtime_finish();
}
fn show(label: &str, value: CMono) {
    println!(
        "{label}={}:[{},{}]",
        value.tag, value.payload.a, value.payload.b
    );
}
fn main() {
    unsafe {
        show("echo_opt_some", echo_opt(CMono { tag: 0, payload: CStruct2 { a: 42, b: 9 } }));
        show("echo_opt_none", echo_opt(CMono { tag: 7, payload: CStruct2 { a: 3, b: 5 } }));
        show("echo_flag_some", echo_flag_opt(CMono { tag: 0, payload: CStruct2 { a: 5, b: 99 } }));
        show("echo_flag_none", echo_flag_opt(CMono { tag: 0, payload: CStruct2 { a: 0, b: 99 } }));
        show("make_opt", make_opt());
        show("make_none", make_none());
        show("echo_res_ok", echo_res(CMono { tag: 0, payload: CStruct2 { a: 5, b: 0 } }));
        show("echo_res_err", echo_res(CMono { tag: 3, payload: CStruct2 { a: -3, b: 99 } }));
        show("make_ok", make_ok());
        show("make_err", make_err());
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar struct option/result host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=structoptown", "host-owned");
    let llvm_host = compile_host("static=structoptllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_opt_some=0:[42,1]\necho_opt_none=1:[0,0]\necho_flag_some=0:[1,0]\necho_flag_none=0:[0,0]\nmake_opt=0:[1,0]\nmake_none=1:[0,0]\necho_res_ok=0:[5,0]\necho_res_err=1:[1,0]\nmake_ok=0:[0,0]\nmake_err=1:[1,0]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_struct_options_and_results_match_llvm() {
    let temp = TempDir::new("extern-scalar-struct-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStruct2 { pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMono { pub tag: i64, pub payload: CStruct2 }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_next(x: CMono) -> CMono {
    if x.tag != 0 {
        return CMono { tag: 2, payload: CStruct2 { a: 99, b: 99 } };
    }
    CMono {
        tag: 0,
        payload: CStruct2 {
            a: x.payload.a + 1,
            b: if x.payload.b != 0 { 5 } else { 0 },
        },
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_make() -> CMono {
    CMono { tag: 0, payload: CStruct2 { a: 5, b: -3 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_none() -> CMono {
    CMono { tag: 9, payload: CStruct2 { a: 4, b: 8 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_make(which: i64) -> CMono {
    if which == 0 {
        CMono { tag: 0, payload: CStruct2 { a: 7, b: 4 } }
    } else {
        CMono { tag: 8, payload: CStruct2 { a: 1, b: 0 } }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_swap(x: CMono) -> CMono {
    if x.tag == 0 {
        CMono { tag: 1, payload: CStruct2 { a: x.payload.b, b: 0 } }
    } else {
        CMono { tag: 0, payload: CStruct2 { a: x.payload.b * 2, b: 3 } }
    }
}
"#,
    )
    .expect("write scalar struct option/result bridge");
    let bridge = temp.path().join("libocto_scalar_struct_option_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_struct_options.octo");
    fs::write(
        &source,
        r#"struct Point:
    x: Int
    y: Bool

struct Flag:
    on: Bool

extern "C":
    def rs_opt_next(x: Option[Point]) -> Option[Point]
    def rs_opt_make() -> Option[Point]
    def rs_opt_none() -> Option[Point]
    def rs_res_make(which: Int) -> Result[Point, Flag]
    def rs_res_swap(x: Result[Point, Flag]) -> Result[Flag, Point]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def main():
    a: Option[Point] = rs_opt_next(Some(Point(4, True)))
    match a:
        case Some(p):
            print(p.x)
            print(bit(p.y))
        case None:
            print(-1)
    b: Option[Point] = rs_opt_next(Some(Point(4, False)))
    match b:
        case Some(p):
            print(p.x)
            print(bit(p.y))
        case None:
            print(-2)
    c: Option[Point] = rs_opt_next(None)
    match c:
        case Some(p):
            print(p.x)
        case None:
            print(-3)
    d: Option[Point] = rs_opt_make()
    match d:
        case Some(p):
            print(p.x)
            print(bit(p.y))
        case None:
            print(-4)
    match rs_opt_none():
        case Some(p):
            print(p.x)
        case None:
            print(-5)
    r0: Result[Point, Flag] = rs_res_make(0)
    match r0:
        case Ok(p):
            print(p.x)
            print(bit(p.y))
        case Err(f):
            print(-6)
    r1: Result[Point, Flag] = rs_res_make(1)
    match r1:
        case Ok(p):
            print(-7)
        case Err(f):
            print(bit(f.on))
    s0: Result[Flag, Point] = rs_res_swap(Ok(Point(2, True)))
    match s0:
        case Ok(f):
            print(bit(f.on))
        case Err(p):
            print(p.x)
            print(bit(p.y))
    s1: Result[Flag, Point] = rs_res_swap(Err(Flag(True)))
    match s1:
        case Ok(f):
            print(bit(f.on))
        case Err(p):
            print(p.x)
            print(bit(p.y))
"#,
    )
    .expect("write extern scalar struct option/result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "5\n1\n5\n0\n-3\n5\n1\n-5\n7\n1\n1\n1\n0\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_enum_options_and_results() {
    let temp = TempDir::new("library-scalar-enum-options");
    let source = temp.path().join("owned_scalar_enum_options.octo");
    fs::write(
        &source,
        r#"enum Shape:
    Dot
    Circle(Int)
    Flag(Bool)

enum Unit:
    A
    B

export "C" def echo_opt(x: Option[Shape]) -> Option[Shape]:
    return x

export "C" def echo_unit_opt(x: Option[Unit]) -> Option[Unit]:
    return x

export "C" def make_opt() -> Option[Shape]:
    return Some(Shape.Flag(True))

export "C" def make_none() -> Option[Shape]:
    none_opt: Option[Shape] = None
    return none_opt

export "C" def echo_res(x: Result[Shape, Unit]) -> Result[Shape, Unit]:
    return x

export "C" def make_ok() -> Result[Shape, Unit]:
    return Ok(Shape.Circle(9))

export "C" def make_err() -> Result[Shape, Unit]:
    return Err(Unit.B)
"#,
    )
    .expect("write scalar enum option/result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libenumoptown.a");
    let llvm_archive = temp.path().join("libenumoptllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CMono { tag: i64, a: i64, b: i64 }
unsafe extern "C" {
    fn echo_opt(x: CMono) -> CMono;
    fn echo_unit_opt(x: CMono) -> CMono;
    fn make_opt() -> CMono;
    fn make_none() -> CMono;
    fn echo_res(x: CMono) -> CMono;
    fn make_ok() -> CMono;
    fn make_err() -> CMono;
    fn octo_runtime_finish();
}
fn show(label: &str, value: CMono) {
    println!("{label}={}:{},{}", value.tag, value.a, value.b);
}
fn mono(tag: i64, a: i64, b: i64) -> CMono {
    CMono { tag, a, b }
}
fn main() {
    unsafe {
        show("echo_opt_circle", echo_opt(mono(0, 1, 5)));
        show("echo_opt_dot", echo_opt(mono(0, 0, 99)));
        show("echo_opt_flag", echo_opt(mono(0, 2, 7)));
        show("echo_opt_none", echo_opt(mono(9, 2, 7)));
        show("echo_opt_bad_tag", echo_opt(mono(0, 42, 7)));
        show("echo_unit_b", echo_unit_opt(mono(0, 1, 0)));
        show("echo_unit_bad_tag", echo_unit_opt(mono(0, 9, 7)));
        show("make_opt", make_opt());
        show("make_none", make_none());
        show("echo_res_flag", echo_res(mono(0, 2, 0)));
        show("echo_res_circle", echo_res(mono(0, 1, 4)));
        show("echo_res_err", echo_res(mono(5, 1, 9)));
        show("make_ok", make_ok());
        show("make_err", make_err());
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar enum option/result host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=enumoptown", "host-owned");
    let llvm_host = compile_host("static=enumoptllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_opt_circle=0:1,5\necho_opt_dot=0:0,0\necho_opt_flag=0:2,1\necho_opt_none=1:0,0\necho_opt_bad_tag=0:2,1\necho_unit_b=0:1,0\necho_unit_bad_tag=0:1,0\nmake_opt=0:2,1\nmake_none=1:0,0\necho_res_flag=0:2,0\necho_res_circle=0:1,4\necho_res_err=1:1,0\nmake_ok=0:1,9\nmake_err=1:1,0\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_enum_options_and_results_match_llvm() {
    let temp = TempDir::new("extern-scalar-enum-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMono { pub tag: i64, pub a: i64, pub b: i64 }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_next(x: CMono) -> CMono {
    if x.tag != 0 {
        return CMono { tag: 2, a: 99, b: 99 };
    }
    if x.a == 0 {
        return CMono { tag: 0, a: 1, b: x.b + 1 };
    }
    if x.a == 1 {
        return CMono {
            tag: 0,
            a: 2,
            b: if x.b != 0 { 7 } else { 0 },
        };
    }
    CMono { tag: 0, a: 0, b: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_make() -> CMono {
    CMono { tag: 0, a: 2, b: 5 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_none() -> CMono {
    CMono { tag: 9, a: 1, b: 7 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_bad_tag() -> CMono {
    CMono { tag: 0, a: 9, b: -3 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_make(which: i64) -> CMono {
    if which == 0 {
        CMono { tag: 0, a: 1, b: 4 }
    } else {
        CMono { tag: 7, a: 1, b: 9 }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_swap(x: CMono) -> CMono {
    if x.tag == 0 {
        CMono { tag: 1, a: 1, b: 9 }
    } else {
        CMono {
            tag: 0,
            a: 1,
            b: if x.b > 0 { x.b * 2 } else { 0 },
        }
    }
}
"#,
    )
    .expect("write scalar enum option/result bridge");
    let bridge = temp.path().join("libocto_scalar_enum_option_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_enum_options.octo");
    fs::write(
        &source,
        r#"enum Shape:
    Dot
    Circle(Int)
    Flag(Bool)

enum Unit:
    A
    B

extern "C":
    def rs_opt_next(x: Option[Shape]) -> Option[Shape]
    def rs_opt_make() -> Option[Shape]
    def rs_opt_none() -> Option[Shape]
    def rs_opt_bad_tag() -> Option[Shape]
    def rs_res_make(which: Int) -> Result[Shape, Unit]
    def rs_res_swap(x: Result[Shape, Unit]) -> Result[Shape, Unit]

def shape_value(s: Shape) -> Int:
    match s:
        case Shape.Dot:
            return -7
        case Shape.Circle(v):
            return v
        case Shape.Flag(b):
            if b:
                return -2
            return -1

def unit_value(u: Unit) -> Int:
    match u:
        case Unit.A:
            return -3
        case Unit.B:
            return -4

def main():
    a: Option[Shape] = rs_opt_next(Some(Shape.Circle(4)))
    match a:
        case Some(s):
            print(shape_value(s))
        case None:
            print(99)
    b: Option[Shape] = rs_opt_next(Some(Shape.Dot))
    match b:
        case Some(s):
            print(shape_value(s))
        case None:
            print(99)
    c: Option[Shape] = rs_opt_next(Some(Shape.Flag(True)))
    match c:
        case Some(s):
            print(shape_value(s))
        case None:
            print(99)
    match rs_opt_next(None):
        case Some(s):
            print(shape_value(s))
        case None:
            print(99)
    d: Option[Shape] = rs_opt_make()
    match d:
        case Some(s):
            print(shape_value(s))
        case None:
            print(99)
    match rs_opt_none():
        case Some(s):
            print(shape_value(s))
        case None:
            print(99)
    e: Option[Shape] = rs_opt_bad_tag()
    match e:
        case Some(s):
            print(shape_value(s))
        case None:
            print(99)
    r0: Result[Shape, Unit] = rs_res_make(0)
    match r0:
        case Ok(s):
            print(shape_value(s))
        case Err(u):
            print(unit_value(u))
    r1: Result[Shape, Unit] = rs_res_make(1)
    match r1:
        case Ok(s):
            print(shape_value(s))
        case Err(u):
            print(unit_value(u))
    s0: Result[Shape, Unit] = rs_res_swap(Ok(Shape.Flag(False)))
    match s0:
        case Ok(s):
            print(shape_value(s))
        case Err(u):
            print(unit_value(u))
    s1: Result[Shape, Unit] = rs_res_swap(Err(Unit.A))
    match s1:
        case Ok(s):
            print(shape_value(s))
        case Err(u):
            print(unit_value(u))
"#,
    )
    .expect("write extern scalar enum option/result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "-2\n1\n-7\n99\n-2\n99\n-2\n4\n-4\n-4\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_enum_shape_builtin_payloads() {
    let temp = TempDir::new("library-enum-shape-builtin-payloads");
    let source = temp.path().join("owned_enum_shape_builtin_payloads.octo");
    fs::write(
        &source,
        r#"export "C" def bor_echo_opt(x: Option[Result[Int, Bool]]) -> Option[Result[Int, Bool]]:
    return x

export "C" def bor_make_fail() -> Option[Result[Int, Bool]]:
    return Some(Err(True))

export "C" def bor_make_none() -> Option[Result[Int, Bool]]:
    none_opt: Option[Result[Int, Bool]] = None
    return none_opt

export "C" def bor_echo_res(x: Result[Option[Int], Result[Bool, Int]]) -> Result[Option[Int], Result[Bool, Int]]:
    return x

export "C" def bor_make_res_ok() -> Result[Option[Int], Result[Bool, Int]]:
    return Ok(Some(6))

export "C" def bor_make_res_err() -> Result[Option[Int], Result[Bool, Int]]:
    return Err(Err(8))
"#,
    )
    .expect("write built-in payload enum option/result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libenumshapeown.a");
    let llvm_archive = temp.path().join("libenumshapellvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CMono { tag: i64, a: i64, b: i64 }
unsafe extern "C" {
    fn bor_echo_opt(x: CMono) -> CMono;
    fn bor_make_fail() -> CMono;
    fn bor_make_none() -> CMono;
    fn bor_echo_res(x: CMono) -> CMono;
    fn bor_make_res_ok() -> CMono;
    fn bor_make_res_err() -> CMono;
    fn octo_runtime_finish();
}
fn show(label: &str, value: CMono) {
    println!("{label}={}:{},{}", value.tag, value.a, value.b);
}
fn mono(tag: i64, a: i64, b: i64) -> CMono {
    CMono { tag, a, b }
}
fn main() {
    unsafe {
        show("opt_ok", bor_echo_opt(mono(0, 0, 5)));
        show("opt_err_true", bor_echo_opt(mono(0, 7, 1)));
        show("opt_err_false", bor_echo_opt(mono(0, 1, 0)));
        show("opt_none_bad_tag", bor_echo_opt(mono(3, 0, 5)));
        show("make_fail", bor_make_fail());
        show("make_none", bor_make_none());
        show("res_ok_some", bor_echo_res(mono(0, 0, 5)));
        show("res_ok_none", bor_echo_res(mono(0, 1, 5)));
        show("res_err_ok_true", bor_echo_res(mono(1, 0, 1)));
        show("res_err_bad_tags", bor_echo_res(mono(4, 9, 7)));
        show("make_res_ok", bor_make_res_ok());
        show("make_res_err", bor_make_res_err());
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write built-in payload enum option/result host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=enumshapeown", "host-owned");
    let llvm_host = compile_host("static=enumshapellvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "opt_ok=0:0,5\nopt_err_true=0:1,1\nopt_err_false=0:1,0\nopt_none_bad_tag=1:0,0\nmake_fail=0:1,1\nmake_none=1:0,0\nres_ok_some=0:0,5\nres_ok_none=0:1,0\nres_err_ok_true=1:0,1\nres_err_bad_tags=1:1,7\nmake_res_ok=0:0,6\nmake_res_err=1:1,8\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_enum_shape_builtin_payloads_match_llvm() {
    let temp = TempDir::new("extern-enum-shape-builtin-payloads");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMono { pub tag: i64, pub a: i64, pub b: i64 }
#[unsafe(no_mangle)]
pub extern "C" fn rs_or_echo(x: CMono) -> CMono {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_or_make(which: i64) -> CMono {
    if which == 0 {
        CMono { tag: 0, a: 0, b: 9 }
    } else if which == 1 {
        CMono { tag: 0, a: 5, b: 7 }
    } else if which == 2 {
        CMono { tag: 6, a: 3, b: 4 }
    } else {
        CMono { tag: 0, a: 1, b: 0 }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rr_echo(x: CMono) -> CMono {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rr_make(which: i64) -> CMono {
    if which == 0 {
        CMono { tag: 0, a: 0, b: 3 }
    } else if which == 1 {
        CMono { tag: 2, a: 0, b: 6 }
    } else if which == 2 {
        CMono { tag: 1, a: 5, b: 7 }
    } else {
        CMono { tag: 0, a: 5, b: 4 }
    }
}
"#,
    )
    .expect("write built-in payload enum option/result bridge");
    let bridge = temp.path().join("libocto_enum_shape_payload_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_enum_shape_builtin_payloads.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_or_echo(x: Option[Result[Int, Bool]]) -> Option[Result[Int, Bool]]
    def rs_or_make(which: Int) -> Option[Result[Int, Bool]]
    def rs_rr_echo(x: Result[Option[Int], Result[Bool, Int]]) -> Result[Option[Int], Result[Bool, Int]]
    def rs_rr_make(which: Int) -> Result[Option[Int], Result[Bool, Int]]

def report_opt(r: Option[Result[Int, Bool]]) -> Int:
    match r:
        case Some(inner):
            match inner:
                case Ok(v):
                    return 100 + v
                case Err(b):
                    if b:
                        return 1
                    return 0
        case None:
            return -1

def report_res(r: Result[Option[Int], Result[Bool, Int]]) -> Int:
    match r:
        case Ok(opt):
            match opt:
                case Some(v):
                    return 200 + v
                case None:
                    return 2
        case Err(inner):
            match inner:
                case Ok(b):
                    if b:
                        return 3
                    return 4
                case Err(v):
                    return 400 + v

def main():
    a: Option[Result[Int, Bool]] = rs_or_echo(Some(Ok(7)))
    print(report_opt(a))
    b: Option[Result[Int, Bool]] = rs_or_echo(Some(Err(True)))
    print(report_opt(b))
    c: Option[Result[Int, Bool]] = rs_or_echo(Some(Err(False)))
    print(report_opt(c))
    d: Option[Result[Int, Bool]] = rs_or_echo(None)
    print(report_opt(d))
    e: Option[Result[Int, Bool]] = rs_or_make(0)
    print(report_opt(e))
    f: Option[Result[Int, Bool]] = rs_or_make(1)
    print(report_opt(f))
    g: Option[Result[Int, Bool]] = rs_or_make(2)
    print(report_opt(g))
    h: Option[Result[Int, Bool]] = rs_or_make(3)
    print(report_opt(h))
    i: Result[Option[Int], Result[Bool, Int]] = rs_rr_echo(Ok(Some(4)))
    print(report_res(i))
    j: Result[Option[Int], Result[Bool, Int]] = rs_rr_echo(Ok(None))
    print(report_res(j))
    k: Result[Option[Int], Result[Bool, Int]] = rs_rr_echo(Err(Ok(True)))
    print(report_res(k))
    l: Result[Option[Int], Result[Bool, Int]] = rs_rr_echo(Err(Err(6)))
    print(report_res(l))
    m: Result[Option[Int], Result[Bool, Int]] = rs_rr_make(0)
    print(report_res(m))
    n: Result[Option[Int], Result[Bool, Int]] = rs_rr_make(1)
    print(report_res(n))
    o: Result[Option[Int], Result[Bool, Int]] = rs_rr_make(2)
    print(report_res(o))
    p: Result[Option[Int], Result[Bool, Int]] = rs_rr_make(3)
    print(report_res(p))
"#,
    )
    .expect("write extern built-in payload enum option/result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "107\n1\n0\n-1\n109\n1\n-1\n0\n204\n2\n3\n406\n203\n3\n407\n2\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_mixed_scalar_string_results() {
    let temp = TempDir::new("library-mixed-scalar-string-results");
    let source = temp.path().join("owned_mixed_scalar_string_results.octo");
    fs::write(
        &source,
        r#"export "C" def mix_is_echo(x: Result[Int, Str]) -> Result[Int, Str]:
    return x

export "C" def mix_is_make(which: Int) -> Result[Int, Str]:
    if which == 0:
        return Ok(42)
    return Err("bad" + "!")

export "C" def mix_bs_echo(x: Result[Bool, Str]) -> Result[Bool, Str]:
    return x

export "C" def mix_sb_echo(x: Result[Str, Bool]) -> Result[Str, Bool]:
    return x

export "C" def mix_sb_make(which: Int) -> Result[Str, Bool]:
    if which == 0:
        return Ok("lit")
    return Err(True)

export "C" def mix_si_wrap(x: Result[Str, Int]) -> Result[Str, Int]:
    match x:
        case Ok(s):
            return Ok("<" + s + ">")
        case Err(n):
            return Err(n + 1)

export "C" def mix_si_len(x: Result[Str, Int]) -> Int:
    match x:
        case Ok(s):
            return len(s)
        case Err(n):
            return n
"#,
    )
    .expect("write mixed scalar/string result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libmixstrresowned.a");
    let llvm_archive = temp.path().join("libmixstrresllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CMono { tag: i64, a: i64, b: i64 }
unsafe extern "C" {
    fn mix_is_echo(x: CMono) -> CMono;
    fn mix_is_make(which: i64) -> CMono;
    fn mix_bs_echo(x: CMono) -> CMono;
    fn mix_sb_echo(x: CMono) -> CMono;
    fn mix_sb_make(which: i64) -> CMono;
    fn mix_si_wrap(x: CMono) -> CMono;
    fn mix_si_len(x: CMono) -> i64;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn mono(tag: i64, a: i64, b: i64) -> CMono {
    CMono { tag, a, b }
}
fn own(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) }
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_words(ptr: i64, len: i64) -> String {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    String::from_utf8(bytes).expect("utf-8")
}
fn main() {
    unsafe {
        let r = mix_is_echo(mono(0, 7, 99));
        println!("is_ok={}:{},{}", r.tag, r.a, r.b);
        let (p, l) = own(b"oops");
        let r = mix_is_echo(mono(5, p, l));
        println!("is_err={}:{}", r.tag, take_words(r.a, r.b));
        let r = mix_is_make(0);
        println!("is_make_ok={}:{},{}", r.tag, r.a, r.b);
        let r = mix_is_make(1);
        println!("is_make_err={}:{}", r.tag, take_words(r.a, r.b));
        let r = mix_bs_echo(mono(0, 5, 77));
        println!("bs_true={}:{},{}", r.tag, r.a, r.b);
        let r = mix_bs_echo(mono(0, 0, 77));
        println!("bs_false={}:{},{}", r.tag, r.a, r.b);
        let (p, l) = own(b"no");
        let r = mix_bs_echo(mono(3, p, l));
        println!("bs_err={}:{}", r.tag, take_words(r.a, r.b));
        let (p, l) = own(b"hi");
        let r = mix_sb_echo(mono(0, p, l));
        println!("sb_ok={}:{}", r.tag, take_words(r.a, r.b));
        let r = mix_sb_echo(mono(2, 9, 99));
        println!("sb_err={}:{},{}", r.tag, r.a, r.b);
        let r = mix_sb_make(0);
        println!("sb_make_ok={}:{}", r.tag, take_words(r.a, r.b));
        let r = mix_sb_make(1);
        println!("sb_make_err={}:{},{}", r.tag, r.a, r.b);
        let (p, l) = own(b"x");
        let r = mix_si_wrap(mono(0, p, l));
        println!("si_wrap_ok={}:{}", r.tag, take_words(r.a, r.b));
        let r = mix_si_wrap(mono(8, 4, 99));
        println!("si_wrap_err={}:{},{}", r.tag, r.a, r.b);
        let (p, l) = own(b"hello");
        println!("si_len_ok={}", mix_si_len(mono(0, p, l)));
        println!("si_len_err={}", mix_si_len(mono(9, 12, 77)));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write mixed scalar/string result host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=mixstrresowned", "host-owned");
    let llvm_host = compile_host("static=mixstrresllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "is_ok=0:7,0\nis_err=1:oops\nis_make_ok=0:42,0\nis_make_err=1:bad!\nbs_true=0:1,0\nbs_false=0:0,0\nbs_err=1:no\nsb_ok=0:hi\nsb_err=1:1,0\nsb_make_ok=0:lit\nsb_make_err=1:1,0\nsi_wrap_ok=0:<x>\nsi_wrap_err=1:5,0\nsi_len_ok=5\nsi_len_err=12\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_mixed_scalar_string_results_match_llvm() {
    let temp = TempDir::new("extern-mixed-scalar-string-results");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMono { pub tag: i64, pub a: i64, pub b: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn own_bytes(bytes: &[u8]) -> CMono {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    CMono { tag: 0, a: ptr as i64, b: bytes.len() as i64 }
}
fn take_bytes(a: i64, b: i64) -> Vec<u8> {
    let bytes = if b == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(a as *const u8, b as usize) }.to_vec()
    };
    unsafe { octo_free(a as *mut u8) };
    bytes
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_mix_is_make(which: i64) -> CMono {
    if which == 0 {
        CMono { tag: 0, a: 42, b: 99 }
    } else {
        let mut m = own_bytes(b"bad!");
        m.tag = 7;
        m
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_mix_bs_flip(x: CMono) -> CMono {
    if x.tag == 0 {
        let mut m = own_bytes(b"flag");
        m.tag = 5;
        m
    } else {
        let len = take_bytes(x.a, x.b).len() as i64;
        CMono { tag: 0, a: if len > 0 { 1 } else { 0 }, b: 77 }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_mix_sb_make(which: i64) -> CMono {
    if which == 0 {
        own_bytes(b"made")
    } else {
        CMono { tag: 3, a: 5, b: 88 }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_mix_si_wrap(x: CMono) -> CMono {
    if x.tag == 0 {
        let bytes = take_bytes(x.a, x.b);
        let mut wrapped = Vec::with_capacity(bytes.len() + 2);
        wrapped.push(b'[');
        wrapped.extend_from_slice(&bytes);
        wrapped.push(b']');
        own_bytes(&wrapped)
    } else {
        CMono { tag: 1, a: x.a + 1, b: 77 }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_mix_si_len(x: CMono) -> i64 {
    if x.tag == 0 {
        take_bytes(x.a, x.b).len() as i64
    } else {
        x.a
    }
}
"#,
    )
    .expect("write mixed scalar/string result bridge");
    let bridge = temp
        .path()
        .join("libocto_mixed_scalar_string_result_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_mixed_scalar_string_results.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_mix_is_make(which: Int) -> Result[Int, Str]
    def rs_mix_bs_flip(x: Result[Bool, Str]) -> Result[Bool, Str]
    def rs_mix_sb_make(which: Int) -> Result[Str, Bool]
    def rs_mix_si_wrap(x: Result[Str, Int]) -> Result[Str, Int]
    def rs_mix_si_len(x: Result[Str, Int]) -> Int

def main():
    r0: Result[Int, Str] = rs_mix_is_make(0)
    match r0:
        case Ok(v):
            print(v)
        case Err(s):
            print(s)
    r1: Result[Int, Str] = rs_mix_is_make(1)
    match r1:
        case Ok(v):
            print(v)
        case Err(s):
            print(s)
    r2: Result[Bool, Str] = rs_mix_bs_flip(Ok(True))
    match r2:
        case Ok(b):
            print(b)
        case Err(s):
            print(s)
    r3: Result[Bool, Str] = rs_mix_bs_flip(Ok(False))
    match r3:
        case Ok(b):
            print(b)
        case Err(s):
            print(s)
    r4: Result[Bool, Str] = rs_mix_bs_flip(Err("xyz"))
    match r4:
        case Ok(b):
            print(b)
        case Err(s):
            print(s)
    r5: Result[Bool, Str] = rs_mix_bs_flip(Err(""))
    match r5:
        case Ok(b):
            print(b)
        case Err(s):
            print(s)
    r6: Result[Str, Bool] = rs_mix_sb_make(0)
    match r6:
        case Ok(s):
            print(s)
        case Err(b):
            print(b)
    r7: Result[Str, Bool] = rs_mix_sb_make(1)
    match r7:
        case Ok(s):
            print(s)
        case Err(b):
            print(b)
    r8: Result[Str, Int] = rs_mix_si_wrap(Ok("ab"))
    match r8:
        case Ok(s):
            print(s)
        case Err(n):
            print(n)
    r9: Result[Str, Int] = rs_mix_si_wrap(Err(9))
    match r9:
        case Ok(s):
            print(s)
        case Err(n):
            print(n)
    print(rs_mix_si_len(Ok("hello")))
    print(rs_mix_si_len(Err(13)))
"#,
    )
    .expect("write extern mixed scalar/string result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "42\nbad!\nflag\nflag\ntrue\nfalse\nmade\ntrue\n[ab]\n10\n5\n13\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_mixed_scalar_string_result_lists() {
    let temp = TempDir::new("library-mixed-scalar-string-result-lists");
    let source = temp
        .path()
        .join("owned_mixed_scalar_string_result_lists.octo");
    fs::write(
        &source,
        r#"export "C" def rows_is_echo(xs: List[Result[Int, Str]]) -> List[Result[Int, Str]]:
    return xs

export "C" def rows_is_make() -> List[Result[Int, Str]]:
    rows: List[Result[Int, Str]] = [Ok(7), Err("bad" + "!"), Ok(42)]
    return rows

export "C" def rows_bs_flip(xs: List[Result[Bool, Str]]) -> List[Result[Bool, Str]]:
    return xs

export "C" def rows_si_echo(xs: List[Result[Str, Int]]) -> List[Result[Str, Int]]:
    return xs

export "C" def rows_si_make() -> List[Result[Str, Int]]:
    rows: List[Result[Str, Int]] = [Ok("lit"), Err(4), Ok("a" + "b")]
    return rows

export "C" def rows_is_len(xs: List[Result[Int, Str]]) -> Int:
    n = 0
    for i in 0..len(xs):
        r: Result[Int, Str] = xs[i].clone()
        match r:
            case Ok(v):
                n += v
            case Err(s):
                n += len(s)
    return n
"#,
    )
    .expect("write mixed scalar/string result list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libmixstrreslistowned.a");
    let llvm_archive = temp.path().join("libmixstrreslistllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CMono { tag: i64, a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut CMono, len: i64 }
unsafe extern "C" {
    fn rows_is_echo(xs: CList) -> CList;
    fn rows_is_make() -> CList;
    fn rows_bs_flip(xs: CList) -> CList;
    fn rows_si_echo(xs: CList) -> CList;
    fn rows_si_make() -> CList;
    fn rows_is_len(xs: CList) -> i64;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) }
    }
    (ptr as i64, bytes.len() as i64)
}
fn make_rows(rows: &[CMono]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) } as *mut CMono;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn take_str(ptr: i64, len: i64) -> String {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    String::from_utf8(bytes).expect("utf-8")
}
fn free_rows(list: CList) {
    unsafe { octo_free(list.ptr as *mut u8) };
}
fn show_int_str(list: CList) -> String {
    let mut parts = Vec::new();
    for index in 0..list.len as usize {
        let row = unsafe { *list.ptr.add(index) };
        if row.tag == 0 {
            parts.push(format!("ok={}:{},{}", row.tag, row.a, row.b));
        } else {
            parts.push(format!("err={}:{}", row.tag, take_str(row.a, row.b)));
        }
    }
    free_rows(list);
    parts.join(";")
}
fn show_bool_str(list: CList) -> String {
    let mut parts = Vec::new();
    for index in 0..list.len as usize {
        let row = unsafe { *list.ptr.add(index) };
        if row.tag == 0 {
            parts.push(format!("ok={}:{},{}", row.tag, row.a, row.b));
        } else {
            parts.push(format!("err={}:{}", row.tag, take_str(row.a, row.b)));
        }
    }
    free_rows(list);
    parts.join(";")
}
fn show_str_int(list: CList) -> String {
    let mut parts = Vec::new();
    for index in 0..list.len as usize {
        let row = unsafe { *list.ptr.add(index) };
        if row.tag == 0 {
            parts.push(format!("ok={}:{}", row.tag, take_str(row.a, row.b)));
        } else {
            parts.push(format!("err={}:{},{}", row.tag, row.a, row.b));
        }
    }
    free_rows(list);
    parts.join(";")
}
fn main() {
    unsafe {
        let (p1, l1) = alloc_bytes(b"oops");
        let in1 = make_rows(&[
            CMono { tag: 0, a: 7, b: 99 },
            CMono { tag: 5, a: p1, b: l1 },
            CMono { tag: 0, a: -3, b: 55 },
        ]);
        println!("is_echo={}", show_int_str(rows_is_echo(in1)));
        println!("is_make={}", show_int_str(rows_is_make()));
        let (p2, l2) = alloc_bytes(b"no");
        let in2 = make_rows(&[
            CMono { tag: 0, a: 5, b: 77 },
            CMono { tag: 0, a: 0, b: 77 },
            CMono { tag: 9, a: p2, b: l2 },
        ]);
        println!("bs_echo={}", show_bool_str(rows_bs_flip(in2)));
        let (p3, l3) = alloc_bytes(b"hi");
        let in3 = make_rows(&[
            CMono { tag: 0, a: p3, b: l3 },
            CMono { tag: 7, a: 5, b: 88 },
        ]);
        println!("si_echo={}", show_str_int(rows_si_echo(in3)));
        println!("si_make={}", show_str_int(rows_si_make()));
        let (p4, l4) = alloc_bytes(b"abcd");
        let in4 = make_rows(&[
            CMono { tag: 0, a: 3, b: 99 },
            CMono { tag: 4, a: p4, b: l4 },
        ]);
        println!("is_len={}", rows_is_len(in4));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write mixed scalar/string result list host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=mixstrreslistowned", "host-owned");
    let llvm_host = compile_host("static=mixstrreslistllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "is_echo=ok=0:7,0;err=1:oops;ok=0:-3,0\nis_make=ok=0:7,0;err=1:bad!;ok=0:42,0\nbs_echo=ok=0:1,0;ok=0:0,0;err=1:no\nsi_echo=ok=0:hi;err=1:5,0\nsi_make=ok=0:lit;err=1:4,0;ok=0:ab\nis_len=7\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_mixed_scalar_string_result_lists_match_llvm() {
    let temp = TempDir::new("extern-mixed-scalar-string-result-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMono { pub tag: i64, pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut CMono, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn own_bytes(bytes: &[u8]) -> CMono {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    CMono { tag: 0, a: ptr as i64, b: bytes.len() as i64 }
}
fn take_bytes(a: i64, b: i64) -> Vec<u8> {
    let bytes = if b == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(a as *const u8, b as usize) }.to_vec()
    };
    unsafe { octo_free(a as *mut u8) };
    bytes
}
fn alloc_rows(rows: &[CMono]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) } as *mut CMono;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_is_next(xs: CList) -> CList {
    let mut out = Vec::with_capacity(xs.len as usize);
    for index in 0..xs.len as usize {
        let row = unsafe { *xs.ptr.add(index) };
        if row.tag == 0 {
            out.push(CMono { tag: 0, a: row.a * 2, b: 0 });
        } else {
            let mut bytes = take_bytes(row.a, row.b);
            bytes.push(b'!');
            let mut made = own_bytes(&bytes);
            made.tag = 1;
            out.push(made);
        }
    }
    unsafe { octo_free(xs.ptr as *mut u8) };
    alloc_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_is_make() -> CList {
    let mut err = own_bytes(b"no");
    err.tag = 1;
    alloc_rows(&[CMono { tag: 0, a: 11, b: 0 }, err])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_sb_flip(xs: CList) -> CList {
    let mut out = Vec::with_capacity(xs.len as usize);
    for index in 0..xs.len as usize {
        let row = unsafe { *xs.ptr.add(index) };
        if row.tag == 0 {
            let bytes = take_bytes(row.a, row.b);
            out.push(CMono { tag: 1, a: i64::from(!bytes.is_empty()), b: 0 });
        } else {
            let bytes: &[u8] = if row.a != 0 { b"flag" } else { b"none" };
            out.push(own_bytes(bytes));
        }
    }
    unsafe { octo_free(xs.ptr as *mut u8) };
    alloc_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_si_make() -> CList {
    alloc_rows(&[own_bytes(b"made"), CMono { tag: 7, a: 9, b: 55 }])
}
"#,
    )
    .expect("write mixed scalar/string result list bridge");
    let bridge = temp
        .path()
        .join("libocto_mixed_scalar_string_result_list_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp
        .path()
        .join("extern_mixed_scalar_string_result_lists.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_rows_is_next(xs: List[Result[Int, Str]]) -> List[Result[Int, Str]]
    def rs_rows_is_make() -> List[Result[Int, Str]]
    def rs_rows_sb_flip(xs: List[Result[Str, Bool]]) -> List[Result[Str, Bool]]
    def rs_rows_si_make() -> List[Result[Str, Int]]

def main():
    xs: List[Result[Int, Str]] = [Ok(2), Err("a" + "b")]
    ys: List[Result[Int, Str]] = rs_rows_is_next(xs)
    print(len(ys))
    for i in 0..len(ys):
        r: Result[Int, Str] = ys[i].clone()
        match r:
            case Ok(v):
                print(v)
            case Err(s):
                print(s)
    made: List[Result[Int, Str]] = rs_rows_is_make()
    print(len(made))
    for i in 0..len(made):
        r: Result[Int, Str] = made[i].clone()
        match r:
            case Ok(v):
                print(v)
            case Err(s):
                print(s)
    sb: List[Result[Str, Bool]] = [Ok("k" + ""), Err(True), Err(False)]
    flipped: List[Result[Str, Bool]] = rs_rows_sb_flip(sb)
    print(len(flipped))
    for i in 0..len(flipped):
        r: Result[Str, Bool] = flipped[i].clone()
        match r:
            case Ok(s):
                print(s)
            case Err(b):
                if b:
                    print("t")
                else:
                    print("f")
    si: List[Result[Str, Int]] = rs_rows_si_make()
    print(len(si))
    for i in 0..len(si):
        r: Result[Str, Int] = si[i].clone()
        match r:
            case Ok(s):
                print(s)
            case Err(n):
                print(n)
"#,
    )
    .expect("write extern mixed scalar/string result list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "2\n4\nab!\n2\n11\nno\n3\nt\nflag\nnone\n2\nmade\n9\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_mixed_result_option_values_and_lists() {
    let temp = TempDir::new("library-mixed-result-option-values-lists");
    let source = temp.path().join("owned_mixed_result_option.octo");
    fs::write(
        &source,
        r#"export "C" def optmix_is_echo(x: Option[Result[Int, Str]]) -> Option[Result[Int, Str]]:
    return x

export "C" def optmix_is_make(which: Int) -> Option[Result[Int, Str]]:
    if which == 0:
        return Some(Ok(42))
    if which == 1:
        return Some(Err("bad" + "!"))
    if which == 2:
        return Some(Err(""))
    return None

export "C" def optmix_bs_echo(x: Option[Result[Bool, Str]]) -> Option[Result[Bool, Str]]:
    return x

export "C" def optmix_sb_echo(x: Option[Result[Str, Bool]]) -> Option[Result[Str, Bool]]:
    return x

export "C" def optmix_sb_make(which: Int) -> Option[Result[Str, Bool]]:
    if which == 0:
        return Some(Ok("lit"))
    if which == 1:
        return Some(Err(True))
    return None

export "C" def optmix_si_wrap(x: Option[Result[Str, Int]]) -> Option[Result[Str, Int]]:
    match x:
        case Some(r):
            match r:
                case Ok(s):
                    return Some(Ok("<" + s + ">"))
                case Err(n):
                    return Some(Err(n + 1))
        case None:
            return None

export "C" def optmix_is_len(x: Option[Result[Int, Str]]) -> Int:
    match x:
        case Some(r):
            match r:
                case Ok(v):
                    return v
                case Err(s):
                    return len(s)
        case None:
            return -1

export "C" def optmix_rows_is_echo(xs: List[Option[Result[Int, Str]]]) -> List[Option[Result[Int, Str]]]:
    return xs

export "C" def optmix_rows_is_make() -> List[Option[Result[Int, Str]]]:
    rows: List[Option[Result[Int, Str]]] = [Some(Ok(7)), Some(Err("bad" + "!")), None]
    return rows

export "C" def optmix_rows_sb_echo(xs: List[Option[Result[Str, Bool]]]) -> List[Option[Result[Str, Bool]]]:
    return xs

export "C" def optmix_rows_si_make() -> List[Option[Result[Str, Int]]]:
    rows: List[Option[Result[Str, Int]]] = [Some(Ok("lit")), Some(Err(4)), None]
    return rows
"#,
    )
    .expect("write mixed result option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("liboptmixown.a");
    let llvm_archive = temp.path().join("liboptmixllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CRes { tag: i64, a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptRes { tag: i64, inner: CRes }
#[repr(C)]
struct COptResList { ptr: *mut COptRes, len: i64 }
unsafe extern "C" {
    fn optmix_is_echo(x: COptRes) -> COptRes;
    fn optmix_is_make(which: i64) -> COptRes;
    fn optmix_bs_echo(x: COptRes) -> COptRes;
    fn optmix_sb_echo(x: COptRes) -> COptRes;
    fn optmix_sb_make(which: i64) -> COptRes;
    fn optmix_si_wrap(x: COptRes) -> COptRes;
    fn optmix_is_len(x: COptRes) -> i64;
    fn optmix_rows_is_echo(xs: COptResList) -> COptResList;
    fn optmix_rows_is_make() -> COptResList;
    fn optmix_rows_sb_echo(xs: COptResList) -> COptResList;
    fn optmix_rows_si_make() -> COptResList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> String {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    String::from_utf8(bytes).expect("utf-8")
}
fn some_ok(a: i64) -> COptRes {
    COptRes { tag: 0, inner: CRes { tag: 0, a, b: 0 } }
}
fn some_raw(tag: i64, a: i64, b: i64) -> COptRes {
    COptRes { tag: 0, inner: CRes { tag, a, b } }
}
fn some_tag_owned(tag: i64, bytes: &[u8]) -> COptRes {
    let (a, b) = own_bytes(bytes);
    COptRes { tag: 0, inner: CRes { tag, a, b } }
}
fn none_garbage() -> COptRes {
    COptRes { tag: 3, inner: CRes { tag: 2, a: 99, b: 77 } }
}
fn render_outer(tag: i64, inner: CRes) -> String {
    if tag == 1 {
        format!("none:{},{},{}", inner.tag, inner.a, inner.b)
    } else {
        format!("raw:{}:{},{},{}", tag, inner.tag, inner.a, inner.b)
    }
}
fn show_is(value: COptRes) -> String {
    if value.tag != 0 {
        return render_outer(value.tag, value.inner);
    }
    if value.inner.tag == 0 {
        format!("some(ok:{},{})", value.inner.a, value.inner.b)
    } else {
        format!(
            "some(err:{}:{})",
            value.inner.tag,
            take_bytes(value.inner.a, value.inner.b)
        )
    }
}
fn show_sb(value: COptRes) -> String {
    if value.tag != 0 {
        return render_outer(value.tag, value.inner);
    }
    if value.inner.tag == 0 {
        format!("some(ok:{})", take_bytes(value.inner.a, value.inner.b))
    } else {
        format!("some(err:{}:{},{})", value.inner.tag, value.inner.a, value.inner.b)
    }
}
fn alloc_rows(rows: &[COptRes]) -> COptResList {
    let ptr = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut COptRes;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptResList { ptr, len: rows.len() as i64 }
}
fn take_rows_is(list: COptResList) -> String {
    let rows: Vec<COptRes> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    let rendered = rows.iter().map(|row| show_is(*row)).collect::<Vec<_>>().join(";");
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rendered
}
fn take_rows_sb(list: COptResList) -> String {
    let rows: Vec<COptRes> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    let rendered = rows.iter().map(|row| show_sb(*row)).collect::<Vec<_>>().join(";");
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rendered
}
fn main() {
    unsafe {
        println!("is_ok={}", show_is(optmix_is_echo(some_ok(7))));
        println!("is_err={}", show_is(optmix_is_echo(some_tag_owned(1, b"oops"))));
        println!("is_none={}", show_is(optmix_is_echo(none_garbage())));
        for which in 0..4 {
            println!("m{}={}", which, show_is(optmix_is_make(which)));
        }
        println!("bs_true={}", show_is(optmix_bs_echo(some_raw(0, 5, 77))));
        println!("bs_false={}", show_is(optmix_bs_echo(some_raw(0, 0, 77))));
        println!("bs_err={}", show_is(optmix_bs_echo(some_tag_owned(9, b"no"))));
        println!("bs_none={}", show_is(optmix_bs_echo(none_garbage())));
        println!("sb_ok={}", show_sb(optmix_sb_echo(some_tag_owned(0, b"hi"))));
        println!("sb_err={}", show_sb(optmix_sb_echo(some_raw(5, 7, 77))));
        println!("sb_make0={}", show_sb(optmix_sb_make(0)));
        println!("sb_make1={}", show_sb(optmix_sb_make(1)));
        println!("sb_make2={}", show_sb(optmix_sb_make(2)));
        println!("si_wrap_ok={}", show_sb(optmix_si_wrap(some_tag_owned(0, b"x"))));
        println!("si_wrap_err={}", show_sb(optmix_si_wrap(some_raw(1, 4, 0))));
        println!("si_wrap_none={}", show_sb(optmix_si_wrap(none_garbage())));
        println!("is_len_ok={}", optmix_is_len(some_ok(13)));
        println!("is_len_err={}", optmix_is_len(some_tag_owned(1, b"hello")));
        println!("is_len_none={}", optmix_is_len(none_garbage()));
        let in_is = alloc_rows(&[
            some_ok(7),
            some_tag_owned(1, b"oops"),
            none_garbage(),
        ]);
        println!("rows_is_echo={}", take_rows_is(optmix_rows_is_echo(in_is)));
        println!("rows_is_make={}", take_rows_is(optmix_rows_is_make()));
        let in_sb = alloc_rows(&[
            some_tag_owned(0, b"hi"),
            some_raw(5, 9, 77),
            none_garbage(),
        ]);
        println!("rows_sb_echo={}", take_rows_sb(optmix_rows_sb_echo(in_sb)));
        println!("rows_si_make={}", take_rows_sb(optmix_rows_si_make()));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write mixed result option host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=optmixown", "host-owned");
    let llvm_host = compile_host("static=optmixllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = concat!(
        "is_ok=some(ok:7,0)\n",
        "is_err=some(err:1:oops)\n",
        "is_none=none:0,0,0\n",
        "m0=some(ok:42,0)\n",
        "m1=some(err:1:bad!)\n",
        "m2=some(err:1:)\n",
        "m3=none:0,0,0\n",
        "bs_true=some(ok:1,0)\n",
        "bs_false=some(ok:0,0)\n",
        "bs_err=some(err:1:no)\n",
        "bs_none=none:0,0,0\n",
        "sb_ok=some(ok:hi)\n",
        "sb_err=some(err:1:1,0)\n",
        "sb_make0=some(ok:lit)\n",
        "sb_make1=some(err:1:1,0)\n",
        "sb_make2=none:0,0,0\n",
        "si_wrap_ok=some(ok:<x>)\n",
        "si_wrap_err=some(err:1:5,0)\n",
        "si_wrap_none=none:0,0,0\n",
        "is_len_ok=13\n",
        "is_len_err=5\n",
        "is_len_none=-1\n",
        "rows_is_echo=some(ok:7,0);some(err:1:oops);none:0,0,0\n",
        "rows_is_make=some(ok:7,0);some(err:1:bad!);none:0,0,0\n",
        "rows_sb_echo=some(ok:hi);some(err:1:1,0);none:0,0,0\n",
        "rows_si_make=some(ok:lit);some(err:1:4,0);none:0,0,0\n",
    );
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_mixed_result_options_match_llvm() {
    let temp = TempDir::new("extern-mixed-result-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CRes { pub tag: i64, pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptRes { pub tag: i64, pub inner: CRes }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptResList { pub ptr: *mut COptRes, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(a: i64, b: i64) -> Vec<u8> {
    let bytes = if b == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(a as *const u8, b as usize) }.to_vec()
    };
    unsafe { octo_free(a as *mut u8) };
    bytes
}
fn opt(tag: i64, inner: CRes) -> COptRes {
    COptRes { tag, inner }
}
fn none_raw() -> COptRes {
    opt(7, CRes { tag: 9, a: 11, b: 13 })
}
fn make_rows(rows: &[COptRes]) -> COptResList {
    let ptr = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut COptRes;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptResList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optmix_is_make(which: i64) -> COptRes {
    if which == 0 {
        return opt(0, CRes { tag: 0, a: 42, b: 99 });
    }
    if which == 1 {
        let (a, b) = own_bytes(b"bad!");
        return opt(0, CRes { tag: 5, a, b });
    }
    none_raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optmix_si_wrap(x: COptRes) -> COptRes {
    if x.tag != 0 {
        return none_raw();
    }
    if x.inner.tag == 0 {
        let old = take_bytes(x.inner.a, x.inner.b);
        let mut wrapped = Vec::with_capacity(old.len() + 2);
        wrapped.push(b'[');
        wrapped.extend_from_slice(&old);
        wrapped.push(b']');
        let (a, b) = own_bytes(&wrapped);
        return opt(0, CRes { tag: 0, a, b });
    }
    opt(0, CRes { tag: 7, a: x.inner.a + 1, b: 77 })
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optmix_is_len(x: COptRes) -> i64 {
    if x.tag != 0 {
        return -1;
    }
    if x.inner.tag == 0 {
        x.inner.a
    } else {
        take_bytes(x.inner.a, x.inner.b).len() as i64
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optmix_rows_sb_make() -> COptResList {
    let (pa, pb) = own_bytes(b"hi");
    make_rows(&[
        opt(0, CRes { tag: 0, a: pa, b: pb }),
        opt(0, CRes { tag: 9, a: 5, b: 77 }),
        none_raw(),
    ])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optmix_rows_is_flip(xs: COptResList) -> COptResList {
    let mut out = Vec::with_capacity(xs.len as usize);
    for index in 0..xs.len as usize {
        let row = unsafe { *xs.ptr.add(index) };
        if row.tag != 0 {
            out.push(opt(0, CRes { tag: 0, a: 1, b: 0 }));
        } else if row.inner.tag == 0 {
            out.push(opt(0, CRes { tag: 0, a: row.inner.a * 2, b: 0 }));
        } else {
            let mut bytes = take_bytes(row.inner.a, row.inner.b);
            bytes.push(b'!');
            let (a, b) = own_bytes(&bytes);
            out.push(opt(0, CRes { tag: 5, a, b }));
        }
    }
    unsafe { octo_free(xs.ptr as *mut u8) };
    make_rows(&out)
}
"#,
    )
    .expect("write mixed result option bridge");
    let bridge = temp.path().join("libocto_optmix_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_optmix.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_optmix_is_make(which: Int) -> Option[Result[Int, Str]]
    def rs_optmix_si_wrap(x: Option[Result[Str, Int]]) -> Option[Result[Str, Int]]
    def rs_optmix_is_len(x: Option[Result[Int, Str]]) -> Int
    def rs_optmix_rows_sb_make() -> List[Option[Result[Str, Bool]]]
    def rs_optmix_rows_is_flip(xs: List[Option[Result[Int, Str]]]) -> List[Option[Result[Int, Str]]]

def show_is(x: Option[Result[Int, Str]]):
    match x:
        case Some(r):
            match r:
                case Ok(v):
                    print(100 + v)
                case Err(s):
                    print(len(s))
        case None:
            print(0)

def show_sb(x: Option[Result[Str, Bool]]):
    match x:
        case Some(r):
            match r:
                case Ok(s):
                    print(len(s))
                case Err(b):
                    if b:
                        print(1)
                    else:
                        print(-1)
        case None:
            print(0)

def show_si(x: Option[Result[Str, Int]]):
    match x:
        case Some(r):
            match r:
                case Ok(s):
                    print(len(s))
                case Err(n):
                    print(200 + n)
        case None:
            print(-1)

def show_rows_is(rows: List[Option[Result[Int, Str]]]):
    for i in 0..len(rows):
        r: Option[Result[Int, Str]] = rows[i].clone()
        show_is(r)

def main():
    for k in 0..3:
        show_is(rs_optmix_is_make(k))
        show_is(rs_optmix_is_make(k))
    show_is(Some(Ok(7)))
    show_is(Some(Err("oops")))
    show_is(None)
    show_si(rs_optmix_si_wrap(Some(Ok("x"))))
    show_si(rs_optmix_si_wrap(Some(Err(4))))
    show_si(rs_optmix_si_wrap(None))
    print(rs_optmix_is_len(Some(Ok(13))))
    print(rs_optmix_is_len(Some(Err("hello"))))
    print(rs_optmix_is_len(None))
    rows_sb: List[Option[Result[Str, Bool]]] = rs_optmix_rows_sb_make()
    for i in 0..len(rows_sb):
        r: Option[Result[Str, Bool]] = rows_sb[i].clone()
        show_sb(r)
    rows_is: List[Option[Result[Int, Str]]] = [Some(Ok(4)), Some(Err("ab")), None]
    flipped: List[Option[Result[Int, Str]]] = rs_optmix_rows_is_flip(rows_is)
    show_rows_is(flipped)
"#,
    )
    .expect("write extern mixed result option fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = concat!(
        "142\n", "142\n", "4\n", "4\n", "0\n", "0\n", "107\n", "4\n", "0\n", "3\n", "205\n",
        "-1\n", "13\n", "5\n", "-1\n", "2\n", "1\n", "0\n", "108\n", "3\n", "101\n",
    );
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_str_result_option_values_and_lists() {
    let temp = TempDir::new("library-str-result-option-values-lists");
    let source = temp.path().join("owned_str_result_option.octo");
    fs::write(
        &source,
        r#"export "C" def optstrres_echo(x: Option[Result[Str, Str]]) -> Option[Result[Str, Str]]:
    return x

export "C" def optstrres_make(which: Int) -> Option[Result[Str, Str]]:
    if which == 0:
        return Some(Ok("ok" + "!"))
    if which == 1:
        return Some(Err("bad" + "!"))
    if which == 2:
        return Some(Err(""))
    return None

export "C" def optstrres_wrap(x: Option[Result[Str, Str]]) -> Option[Result[Str, Str]]:
    match x:
        case Some(r):
            match r:
                case Ok(s):
                    return Some(Ok("<" + s + ">"))
                case Err(s):
                    return Some(Err(s + "?"))
        case None:
            return None

export "C" def optstrres_len(x: Option[Result[Str, Str]]) -> Int:
    match x:
        case Some(r):
            match r:
                case Ok(s):
                    return len(s)
                case Err(s):
                    return len(s)
        case None:
            return -1

export "C" def optstrres_rows_echo(xs: List[Option[Result[Str, Str]]]) -> List[Option[Result[Str, Str]]]:
    return xs

export "C" def optstrres_rows_make() -> List[Option[Result[Str, Str]]]:
    rows: List[Option[Result[Str, Str]]] = [Some(Ok("a" + "b")), Some(Err("c" + "d")), None]
    return rows

export "C" def optstrres_rows_score(xs: List[Option[Result[Str, Str]]]) -> Int:
    total = 0
    for i in 0..len(xs):
        r: Option[Result[Str, Str]] = xs[i].clone()
        match r:
            case Some(res):
                match res:
                    case Ok(s):
                        total += len(s)
                    case Err(s):
                        total += 10 + len(s)
            case None:
                total += 100
    return total
"#,
    )
    .expect("write str result option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("liboptstrresown.a");
    let llvm_archive = temp.path().join("liboptstrresllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CRes { tag: i64, a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptRes { tag: i64, inner: CRes }
#[repr(C)]
struct COptResList { ptr: *mut COptRes, len: i64 }
unsafe extern "C" {
    fn optstrres_echo(x: COptRes) -> COptRes;
    fn optstrres_make(which: i64) -> COptRes;
    fn optstrres_wrap(x: COptRes) -> COptRes;
    fn optstrres_len(x: COptRes) -> i64;
    fn optstrres_rows_echo(xs: COptResList) -> COptResList;
    fn optstrres_rows_make() -> COptResList;
    fn optstrres_rows_score(xs: COptResList) -> i64;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> String {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    String::from_utf8(bytes).expect("utf-8")
}
fn some_ok(bytes: &[u8]) -> COptRes {
    let (a, b) = own_bytes(bytes);
    COptRes { tag: 0, inner: CRes { tag: 0, a, b } }
}
fn some_raw(tag: i64, a: i64, b: i64) -> COptRes {
    COptRes { tag: 0, inner: CRes { tag, a, b } }
}
fn some_err(bytes: &[u8]) -> COptRes {
    let (a, b) = own_bytes(bytes);
    COptRes { tag: 0, inner: CRes { tag: 1, a, b } }
}
fn none_garbage() -> COptRes {
    COptRes { tag: 3, inner: CRes { tag: 2, a: 99, b: 77 } }
}
fn render_outer(tag: i64, inner: CRes) -> String {
    if tag == 1 {
        format!("none:{},{},{}", inner.tag, inner.a, inner.b)
    } else {
        format!("raw:{}:{},{},{}", tag, inner.tag, inner.a, inner.b)
    }
}
fn show(value: COptRes) -> String {
    if value.tag != 0 {
        return render_outer(value.tag, value.inner);
    }
    if value.inner.tag == 0 {
        format!("some(ok:{})", take_bytes(value.inner.a, value.inner.b))
    } else {
        format!(
            "some(err:{}:{})",
            value.inner.tag,
            take_bytes(value.inner.a, value.inner.b)
        )
    }
}
fn alloc_rows(rows: &[COptRes]) -> COptResList {
    let ptr = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut COptRes;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptResList { ptr, len: rows.len() as i64 }
}
fn take_rows(list: COptResList) -> String {
    let rows: Vec<COptRes> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    let rendered = rows.iter().map(|row| show(*row)).collect::<Vec<_>>().join(";");
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rendered
}
fn main() {
    unsafe {
        println!("echo_ok={}", show(optstrres_echo(some_ok(b"hi"))));
        println!("echo_err={}", show(optstrres_echo(some_err(b"oops"))));
        println!("echo_err_raw={}", show(optstrres_echo(some_raw(7, {
            let (a, b) = own_bytes(b"oops2");
            a
        }, 5))));
        println!("echo_none={}", show(optstrres_echo(none_garbage())));
        for which in 0..4 {
            println!("m{}={}", which, show(optstrres_make(which)));
        }
        println!("wrap_ok={}", show(optstrres_wrap(some_ok(b"x"))));
        println!("wrap_err={}", show(optstrres_wrap(some_err(b"y"))));
        println!("wrap_none={}", show(optstrres_wrap(none_garbage())));
        println!("len_ok={}", optstrres_len(some_ok(b"abc")));
        println!("len_err={}", optstrres_len(some_err(b"wxyz")));
        println!("len_none={}", optstrres_len(none_garbage()));
        let rows_in = alloc_rows(&[
            some_ok(b"ab"),
            some_err(b"cd"),
            none_garbage(),
        ]);
        println!("rows_echo={}", take_rows(optstrres_rows_echo(rows_in)));
        println!("rows_make={}", take_rows(optstrres_rows_make()));
        let rows_score = alloc_rows(&[
            some_ok(b"ab"),
            some_err(b"cd"),
            none_garbage(),
        ]);
        println!("rows_score={}", optstrres_rows_score(rows_score));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write str result option host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=optstrresown", "host-owned");
    let llvm_host = compile_host("static=optstrresllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = concat!(
        "echo_ok=some(ok:hi)\n",
        "echo_err=some(err:1:oops)\n",
        "echo_err_raw=some(err:1:oops2)\n",
        "echo_none=none:0,0,0\n",
        "m0=some(ok:ok!)\n",
        "m1=some(err:1:bad!)\n",
        "m2=some(err:1:)\n",
        "m3=none:0,0,0\n",
        "wrap_ok=some(ok:<x>)\n",
        "wrap_err=some(err:1:y?)\n",
        "wrap_none=none:0,0,0\n",
        "len_ok=3\n",
        "len_err=4\n",
        "len_none=-1\n",
        "rows_echo=some(ok:ab);some(err:1:cd);none:0,0,0\n",
        "rows_make=some(ok:ab);some(err:1:cd);none:0,0,0\n",
        "rows_score=114\n",
    );
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_library_exports_option_str_result_values_and_lists() {
    let temp = TempDir::new("library-option-str-result-values-lists");
    let source = temp.path().join("owned_option_str_result.octo");
    fs::write(
        &source,
        r#"export "C" def optstrres_echo(x: Result[Option[Str], Option[Str]]) -> Result[Option[Str], Option[Str]]:
    return x

export "C" def optstrres_make(which: Int) -> Result[Option[Str], Option[Str]]:
    if which == 0:
        return Ok(Some("ok" + "!"))
    if which == 1:
        return Ok(None)
    if which == 2:
        return Err(Some("bad" + "!"))
    if which == 3:
        return Err(None)
    return Ok(Some(""))

export "C" def optstrres_wrap(x: Result[Option[Str], Option[Str]]) -> Result[Option[Str], Option[Str]]:
    match x:
        case Ok(inner):
            match inner:
                case Some(s):
                    return Err(Some("<" + s + ">"))
                case None:
                    return Err(None)
        case Err(inner):
            match inner:
                case Some(s):
                    return Ok(Some(s + "?"))
                case None:
                    return Ok(None)

export "C" def optstrres_code(x: Result[Option[Str], Option[Str]]) -> Int:
    match x:
        case Ok(inner):
            match inner:
                case Some(s):
                    return len(s)
                case None:
                    return -1
        case Err(inner):
            match inner:
                case Some(s):
                    return 100 + len(s)
                case None:
                    return -2

export "C" def optstrres_rows_echo(xs: List[Result[Option[Str], Option[Str]]]) -> List[Result[Option[Str], Option[Str]]]:
    return xs

export "C" def optstrres_rows_make() -> List[Result[Option[Str], Option[Str]]]:
    rows: List[Result[Option[Str], Option[Str]]] = [Ok(Some("a" + "b")), Ok(None), Err(Some("c" + "d")), Err(None)]
    return rows

export "C" def optstrres_rows_code(xs: List[Result[Option[Str], Option[Str]]]) -> Int:
    total = 0
    for i in 0..len(xs):
        r: Result[Option[Str], Option[Str]] = xs[i].clone()
        match r:
            case Ok(inner):
                match inner:
                    case Some(s):
                        total += len(s)
                    case None:
                        total += 10
            case Err(inner):
                match inner:
                    case Some(s):
                        total += 100 + len(s)
                    case None:
                        total += 1000
    return total

export "C" def optstrres_nested_echo(xs: List[List[Result[Option[Str], Option[Str]]]]) -> List[List[Result[Option[Str], Option[Str]]]]:
    return xs

export "C" def optstrres_opt_list_echo(x: Option[List[Result[Option[Str], Option[Str]]]]) -> Option[List[Result[Option[Str], Option[Str]]]]:
    return x
"#,
    )
    .expect("write option str result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("liboptstrresown.a");
    let llvm_archive = temp.path().join("liboptstrresllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CStrOpt { tag: i64, ptr: i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResStrOpt { tag: i64, inner: CStrOpt }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResStrOptList { ptr: *mut CResStrOpt, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResStrOptGrid { ptr: *mut CResStrOptList, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptResList { tag: i64, value: CResStrOptList }
unsafe extern "C" {
    fn optstrres_echo(x: CResStrOpt) -> CResStrOpt;
    fn optstrres_make(which: i64) -> CResStrOpt;
    fn optstrres_wrap(x: CResStrOpt) -> CResStrOpt;
    fn optstrres_code(x: CResStrOpt) -> i64;
    fn optstrres_rows_echo(xs: CResStrOptList) -> CResStrOptList;
    fn optstrres_rows_make() -> CResStrOptList;
    fn optstrres_rows_code(xs: CResStrOptList) -> i64;
    fn optstrres_nested_echo(xs: CResStrOptGrid) -> CResStrOptGrid;
    fn optstrres_opt_list_echo(x: COptResList) -> COptResList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> String {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    String::from_utf8(bytes).expect("utf-8")
}
fn ok_some(bytes: &[u8]) -> CResStrOpt {
    let (ptr, len) = own_bytes(bytes);
    CResStrOpt { tag: 0, inner: CStrOpt { tag: 0, ptr, len } }
}
fn ok_none() -> CResStrOpt {
    CResStrOpt { tag: 0, inner: CStrOpt { tag: 9, ptr: 11, len: 13 } }
}
fn err_some(bytes: &[u8]) -> CResStrOpt {
    let (ptr, len) = own_bytes(bytes);
    CResStrOpt { tag: 7, inner: CStrOpt { tag: 0, ptr, len } }
}
fn err_none() -> CResStrOpt {
    CResStrOpt { tag: 3, inner: CStrOpt { tag: 9, ptr: 11, len: 13 } }
}
fn show(value: CResStrOpt) -> String {
    let branch = if value.tag == 0 {
        "ok".to_string()
    } else if value.tag == 1 {
        "err".to_string()
    } else {
        format!("rawtag:{}", value.tag)
    };
    if value.inner.tag == 0 {
        format!("{branch}:some:{}", take_bytes(value.inner.ptr, value.inner.len))
    } else if value.inner.tag == 1 {
        format!("{branch}:none")
    } else {
        format!(
            "{branch}:rawopt:{}:{},{}",
            value.inner.tag, value.inner.ptr, value.inner.len
        )
    }
}
fn alloc_rows(rows: &[CResStrOpt]) -> CResStrOptList {
    let ptr = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut CResStrOpt;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    CResStrOptList { ptr, len: rows.len() as i64 }
}
fn take_rows(list: CResStrOptList) -> String {
    let rows: Vec<CResStrOpt> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    let rendered = rows.iter().map(|row| show(*row)).collect::<Vec<_>>().join(";");
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rendered
}
fn alloc_grid(groups: &[Vec<CResStrOpt>]) -> CResStrOptGrid {
    let ptr = unsafe { octo_alloc((groups.len() * 16) as i64) } as *mut CResStrOptList;
    for (index, group) in groups.iter().enumerate() {
        unsafe { ptr.add(index).write(alloc_rows(group)) };
    }
    CResStrOptGrid { ptr, len: groups.len() as i64 }
}
fn take_grid(grid: CResStrOptGrid) -> String {
    let groups: Vec<CResStrOptList> = if grid.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(grid.ptr, grid.len as usize) }.to_vec()
    };
    let rendered = groups
        .iter()
        .map(|group| take_rows(*group))
        .collect::<Vec<_>>()
        .join("|");
    if !grid.ptr.is_null() {
        unsafe { octo_free(grid.ptr as *mut u8) };
    }
    rendered
}
fn take_opt_list(value: COptResList) -> String {
    if value.tag == 0 {
        format!("some:{}", take_rows(value.value))
    } else if value.tag == 1 {
        "none".to_string()
    } else {
        format!("rawtag:{}", value.tag)
    }
}
fn main() {
    unsafe {
        println!("echo_ok={}", show(optstrres_echo(ok_some(b"hi"))));
        println!("echo_ok_none={}", show(optstrres_echo(ok_none())));
        println!("echo_err={}", show(optstrres_echo(err_some(b"oops"))));
        println!("echo_err_none={}", show(optstrres_echo(err_none())));
        for which in 0..5 {
            println!("m{}={}", which, show(optstrres_make(which)));
        }
        println!("wrap_ok={}", show(optstrres_wrap(ok_some(b"x"))));
        println!("wrap_ok_none={}", show(optstrres_wrap(ok_none())));
        println!("wrap_err={}", show(optstrres_wrap(err_some(b"y"))));
        println!("wrap_err_none={}", show(optstrres_wrap(err_none())));
        println!("code_ok={}", optstrres_code(ok_some(b"abc")));
        println!("code_ok_none={}", optstrres_code(ok_none()));
        println!("code_err={}", optstrres_code(err_some(b"wxyz")));
        println!("code_err_none={}", optstrres_code(err_none()));
        let rows_in = alloc_rows(&[
            ok_some(b"ab"),
            ok_none(),
            err_some(b"cd"),
            err_none(),
        ]);
        println!("rows_echo={}", take_rows(optstrres_rows_echo(rows_in)));
        println!("rows_make={}", take_rows(optstrres_rows_make()));
        let rows_code = alloc_rows(&[
            ok_some(b"ab"),
            ok_none(),
            err_some(b"cd"),
            err_none(),
        ]);
        println!("rows_code={}", optstrres_rows_code(rows_code));
        let grid = alloc_grid(&[
            vec![ok_some(b"pq"), err_none()],
            Vec::new(),
        ]);
        println!("nested_echo={}", take_grid(optstrres_nested_echo(grid)));
        let opt_rows = COptResList {
            tag: 0,
            value: alloc_rows(&[ok_some(b"xy"), err_none()]),
        };
        println!("opt_list_echo={}", take_opt_list(optstrres_opt_list_echo(opt_rows)));
        let opt_none = COptResList {
            tag: 3,
            value: CResStrOptList { ptr: std::ptr::null_mut(), len: 0 },
        };
        println!("opt_list_none={}", take_opt_list(optstrres_opt_list_echo(opt_none)));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write option str result host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=optstrresown", "host-owned");
    let llvm_host = compile_host("static=optstrresllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = concat!(
        "echo_ok=ok:some:hi\n",
        "echo_ok_none=ok:none\n",
        "echo_err=err:some:oops\n",
        "echo_err_none=err:none\n",
        "m0=ok:some:ok!\n",
        "m1=ok:none\n",
        "m2=err:some:bad!\n",
        "m3=err:none\n",
        "m4=ok:some:\n",
        "wrap_ok=err:some:<x>\n",
        "wrap_ok_none=err:none\n",
        "wrap_err=ok:some:y?\n",
        "wrap_err_none=ok:none\n",
        "code_ok=3\n",
        "code_ok_none=-1\n",
        "code_err=104\n",
        "code_err_none=-2\n",
        "rows_echo=ok:some:ab;ok:none;err:some:cd;err:none\n",
        "rows_make=ok:some:ab;ok:none;err:some:cd;err:none\n",
        "rows_code=1114\n",
        "nested_echo=ok:some:pq;err:none|\n",
        "opt_list_echo=some:ok:some:xy;err:none\n",
        "opt_list_none=none\n",
    );
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_library_exports_asymmetric_option_str_results_and_lists() {
    let temp = TempDir::new("library-asymmetric-option-str-results");
    let source = temp.path().join("owned_asym_option_str_result.octo");
    fs::write(
        &source,
        r#"export "C" def okp_echo(x: Result[Option[Str], Str]) -> Result[Option[Str], Str]:
    return x

export "C" def okp_make(which: Int) -> Result[Option[Str], Str]:
    if which == 0:
        return Ok(Some("ok" + "!"))
    if which == 1:
        return Ok(None)
    if which == 2:
        return Err("bad" + "!")
    return Ok(Some(""))

export "C" def okp_code(x: Result[Option[Str], Str]) -> Int:
    match x:
        case Ok(inner):
            match inner:
                case Some(s):
                    return len(s)
                case None:
                    return -1
        case Err(s):
            return 100 + len(s)

export "C" def okp_rows_echo(xs: List[Result[Option[Str], Str]]) -> List[Result[Option[Str], Str]]:
    return xs

export "C" def okp_rows_make() -> List[Result[Option[Str], Str]]:
    rows: List[Result[Option[Str], Str]] = [Ok(Some("a" + "b")), Ok(None), Err("c" + "d")]
    return rows

export "C" def okp_nested_echo(xs: List[List[Result[Option[Str], Str]]]) -> List[List[Result[Option[Str], Str]]]:
    return xs

export "C" def okp_opt_list_echo(x: Option[List[Result[Option[Str], Str]]]) -> Option[List[Result[Option[Str], Str]]]:
    return x

export "C" def pe_echo(x: Result[Str, Option[Str]]) -> Result[Str, Option[Str]]:
    return x

export "C" def pe_make(which: Int) -> Result[Str, Option[Str]]:
    if which == 0:
        return Ok("yes" + "!")
    if which == 1:
        return Err(Some("bad" + "!"))
    if which == 2:
        return Err(None)
    return Ok("")

export "C" def pe_code(x: Result[Str, Option[Str]]) -> Int:
    match x:
        case Ok(s):
            return len(s)
        case Err(inner):
            match inner:
                case Some(s):
                    return 100 + len(s)
                case None:
                    return -2

export "C" def pe_rows_echo(xs: List[Result[Str, Option[Str]]]) -> List[Result[Str, Option[Str]]]:
    return xs

export "C" def pe_rows_make() -> List[Result[Str, Option[Str]]]:
    rows: List[Result[Str, Option[Str]]] = [Ok("a" + "b"), Err(Some("c" + "d")), Err(None)]
    return rows

export "C" def pe_nested_echo(xs: List[List[Result[Str, Option[Str]]]]) -> List[List[Result[Str, Option[Str]]]]:
    return xs

export "C" def pe_opt_list_echo(x: Option[List[Result[Str, Option[Str]]]]) -> Option[List[Result[Str, Option[Str]]]]:
    return x
"#,
    )
    .expect("write asymmetric option str result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libasymoptstrresown.a");
    let llvm_archive = temp.path().join("libasymoptstrresllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CStrOpt { tag: i64, ptr: i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResStrOpt { tag: i64, inner: CStrOpt }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResStrOptList { ptr: *mut CResStrOpt, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResStrOptGrid { ptr: *mut CResStrOptList, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptResList { tag: i64, value: CResStrOptList }
unsafe extern "C" {
    fn okp_echo(x: CResStrOpt) -> CResStrOpt;
    fn okp_make(which: i64) -> CResStrOpt;
    fn okp_code(x: CResStrOpt) -> i64;
    fn okp_rows_echo(xs: CResStrOptList) -> CResStrOptList;
    fn okp_rows_make() -> CResStrOptList;
    fn okp_nested_echo(xs: CResStrOptGrid) -> CResStrOptGrid;
    fn okp_opt_list_echo(x: COptResList) -> COptResList;
    fn pe_echo(x: CResStrOpt) -> CResStrOpt;
    fn pe_make(which: i64) -> CResStrOpt;
    fn pe_code(x: CResStrOpt) -> i64;
    fn pe_rows_echo(xs: CResStrOptList) -> CResStrOptList;
    fn pe_rows_make() -> CResStrOptList;
    fn pe_nested_echo(xs: CResStrOptGrid) -> CResStrOptGrid;
    fn pe_opt_list_echo(x: COptResList) -> COptResList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> String {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    String::from_utf8(bytes).expect("utf-8")
}
fn okp_ok_some(bytes: &[u8]) -> CResStrOpt {
    let (ptr, len) = own_bytes(bytes);
    CResStrOpt { tag: 0, inner: CStrOpt { tag: 0, ptr, len } }
}
fn okp_ok_none() -> CResStrOpt {
    CResStrOpt { tag: 0, inner: CStrOpt { tag: 9, ptr: 11, len: 13 } }
}
fn okp_err_plain(bytes: &[u8]) -> CResStrOpt {
    let (ptr, len) = own_bytes(bytes);
    CResStrOpt { tag: 5, inner: CStrOpt { tag: 7, ptr, len } }
}
fn pe_ok_plain(bytes: &[u8]) -> CResStrOpt {
    let (ptr, len) = own_bytes(bytes);
    CResStrOpt { tag: 0, inner: CStrOpt { tag: 7, ptr, len } }
}
fn pe_err_some(bytes: &[u8]) -> CResStrOpt {
    let (ptr, len) = own_bytes(bytes);
    CResStrOpt { tag: 5, inner: CStrOpt { tag: 0, ptr, len } }
}
fn pe_err_none() -> CResStrOpt {
    CResStrOpt { tag: 5, inner: CStrOpt { tag: 9, ptr: 11, len: 13 } }
}
fn show_okp(value: CResStrOpt) -> String {
    if value.tag == 1 {
        if value.inner.tag == 0 {
            format!("err:plain:{}", take_bytes(value.inner.ptr, value.inner.len))
        } else {
            format!("err:rawopt:{}:{},{}", value.inner.tag, value.inner.ptr, value.inner.len)
        }
    } else if value.tag == 0 {
        if value.inner.tag == 0 {
            format!("ok:some:{}", take_bytes(value.inner.ptr, value.inner.len))
        } else if value.inner.tag == 1 {
            "ok:none".to_string()
        } else {
            format!("ok:rawopt:{}:{},{}", value.inner.tag, value.inner.ptr, value.inner.len)
        }
    } else {
        format!("rawtag:{}", value.tag)
    }
}
fn show_pe(value: CResStrOpt) -> String {
    if value.tag == 0 {
        if value.inner.tag == 0 {
            format!("ok:plain:{}", take_bytes(value.inner.ptr, value.inner.len))
        } else {
            format!("ok:rawopt:{}:{},{}", value.inner.tag, value.inner.ptr, value.inner.len)
        }
    } else if value.tag == 1 {
        if value.inner.tag == 0 {
            format!("err:some:{}", take_bytes(value.inner.ptr, value.inner.len))
        } else if value.inner.tag == 1 {
            "err:none".to_string()
        } else {
            format!("err:rawopt:{}:{},{}", value.inner.tag, value.inner.ptr, value.inner.len)
        }
    } else {
        format!("rawtag:{}", value.tag)
    }
}
fn alloc_rows(rows: &[CResStrOpt]) -> CResStrOptList {
    let ptr = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut CResStrOpt;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    CResStrOptList { ptr, len: rows.len() as i64 }
}
fn take_rows_rows(list: CResStrOptList) -> Vec<CResStrOpt> {
    let rows: Vec<CResStrOpt> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rows
}
fn take_rows_okp(list: CResStrOptList) -> String {
    take_rows_rows(list)
        .iter()
        .map(|row| show_okp(*row))
        .collect::<Vec<_>>()
        .join(";")
}
fn take_rows_pe(list: CResStrOptList) -> String {
    take_rows_rows(list)
        .iter()
        .map(|row| show_pe(*row))
        .collect::<Vec<_>>()
        .join(";")
}
fn alloc_grid(groups: &[Vec<CResStrOpt>]) -> CResStrOptGrid {
    let ptr = unsafe { octo_alloc((groups.len() * 16) as i64) } as *mut CResStrOptList;
    for (index, group) in groups.iter().enumerate() {
        unsafe { ptr.add(index).write(alloc_rows(group)) };
    }
    CResStrOptGrid { ptr, len: groups.len() as i64 }
}
fn take_grid_okp(grid: CResStrOptGrid) -> String {
    let groups: Vec<CResStrOptList> = if grid.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(grid.ptr, grid.len as usize) }.to_vec()
    };
    let rendered = groups
        .iter()
        .map(|group| take_rows_okp(*group))
        .collect::<Vec<_>>()
        .join("|");
    if !grid.ptr.is_null() {
        unsafe { octo_free(grid.ptr as *mut u8) };
    }
    rendered
}
fn take_grid_pe(grid: CResStrOptGrid) -> String {
    let groups: Vec<CResStrOptList> = if grid.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(grid.ptr, grid.len as usize) }.to_vec()
    };
    let rendered = groups
        .iter()
        .map(|group| take_rows_pe(*group))
        .collect::<Vec<_>>()
        .join("|");
    if !grid.ptr.is_null() {
        unsafe { octo_free(grid.ptr as *mut u8) };
    }
    rendered
}
fn take_opt_list_okp(value: COptResList) -> String {
    if value.tag == 0 {
        format!("some:{}", take_rows_okp(value.value))
    } else if value.tag == 1 {
        "none".to_string()
    } else {
        format!("rawtag:{}", value.tag)
    }
}
fn take_opt_list_pe(value: COptResList) -> String {
    if value.tag == 0 {
        format!("some:{}", take_rows_pe(value.value))
    } else if value.tag == 1 {
        "none".to_string()
    } else {
        format!("rawtag:{}", value.tag)
    }
}
fn main() {
    unsafe {
        println!("okp_echo_ok={}", show_okp(okp_echo(okp_ok_some(b"hi"))));
        println!("okp_echo_none={}", show_okp(okp_echo(okp_ok_none())));
        println!("okp_echo_err={}", show_okp(okp_echo(okp_err_plain(b"oops"))));
        for which in 0..4 {
            println!("okp_m{}={}", which, show_okp(okp_make(which)));
        }
        println!("okp_code_ok={}", okp_code(okp_ok_some(b"abc")));
        println!("okp_code_none={}", okp_code(okp_ok_none()));
        println!("okp_code_err={}", okp_code(okp_err_plain(b"wxyz")));
        let rows = alloc_rows(&[okp_ok_some(b"ab"), okp_ok_none(), okp_err_plain(b"cd")]);
        println!("okp_rows_echo={}", take_rows_okp(okp_rows_echo(rows)));
        println!("okp_rows_make={}", take_rows_okp(okp_rows_make()));
        let grid = alloc_grid(&[vec![okp_ok_some(b"pq"), okp_err_plain(b"rs")], Vec::new()]);
        println!("okp_nested_echo={}", take_grid_okp(okp_nested_echo(grid)));
        let opt_rows = COptResList {
            tag: 0,
            value: alloc_rows(&[okp_ok_some(b"xy"), okp_err_plain(b"zw")]),
        };
        println!("okp_opt_list={}", take_opt_list_okp(okp_opt_list_echo(opt_rows)));
        let opt_none = COptResList {
            tag: 3,
            value: CResStrOptList { ptr: std::ptr::null_mut(), len: 0 },
        };
        println!("okp_opt_none={}", take_opt_list_okp(okp_opt_list_echo(opt_none)));
        println!("pe_echo_ok={}", show_pe(pe_echo(pe_ok_plain(b"hi"))));
        println!("pe_echo_err={}", show_pe(pe_echo(pe_err_some(b"oops"))));
        println!("pe_echo_none={}", show_pe(pe_echo(pe_err_none())));
        for which in 0..4 {
            println!("pe_m{}={}", which, show_pe(pe_make(which)));
        }
        println!("pe_code_ok={}", pe_code(pe_ok_plain(b"abc")));
        println!("pe_code_err={}", pe_code(pe_err_some(b"wxyz")));
        println!("pe_code_none={}", pe_code(pe_err_none()));
        let rows = alloc_rows(&[pe_ok_plain(b"ab"), pe_err_some(b"cd"), pe_err_none()]);
        println!("pe_rows_echo={}", take_rows_pe(pe_rows_echo(rows)));
        println!("pe_rows_make={}", take_rows_pe(pe_rows_make()));
        let grid = alloc_grid(&[vec![pe_ok_plain(b"pq"), pe_err_some(b"rs")], Vec::new()]);
        println!("pe_nested_echo={}", take_grid_pe(pe_nested_echo(grid)));
        let opt_rows = COptResList {
            tag: 0,
            value: alloc_rows(&[pe_ok_plain(b"xy"), pe_err_some(b"zw")]),
        };
        println!("pe_opt_list={}", take_opt_list_pe(pe_opt_list_echo(opt_rows)));
        let opt_none = COptResList {
            tag: 3,
            value: CResStrOptList { ptr: std::ptr::null_mut(), len: 0 },
        };
        println!("pe_opt_none={}", take_opt_list_pe(pe_opt_list_echo(opt_none)));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write asymmetric option str result host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=asymoptstrresown", "host-owned");
    let llvm_host = compile_host("static=asymoptstrresllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = concat!(
        "okp_echo_ok=ok:some:hi\n",
        "okp_echo_none=ok:none\n",
        "okp_echo_err=err:plain:oops\n",
        "okp_m0=ok:some:ok!\n",
        "okp_m1=ok:none\n",
        "okp_m2=err:plain:bad!\n",
        "okp_m3=ok:some:\n",
        "okp_code_ok=3\n",
        "okp_code_none=-1\n",
        "okp_code_err=104\n",
        "okp_rows_echo=ok:some:ab;ok:none;err:plain:cd\n",
        "okp_rows_make=ok:some:ab;ok:none;err:plain:cd\n",
        "okp_nested_echo=ok:some:pq;err:plain:rs|\n",
        "okp_opt_list=some:ok:some:xy;err:plain:zw\n",
        "okp_opt_none=none\n",
        "pe_echo_ok=ok:plain:hi\n",
        "pe_echo_err=err:some:oops\n",
        "pe_echo_none=err:none\n",
        "pe_m0=ok:plain:yes!\n",
        "pe_m1=err:some:bad!\n",
        "pe_m2=err:none\n",
        "pe_m3=ok:plain:\n",
        "pe_code_ok=3\n",
        "pe_code_err=104\n",
        "pe_code_none=-2\n",
        "pe_rows_echo=ok:plain:ab;err:some:cd;err:none\n",
        "pe_rows_make=ok:plain:ab;err:some:cd;err:none\n",
        "pe_nested_echo=ok:plain:pq;err:some:rs|\n",
        "pe_opt_list=some:ok:plain:xy;err:some:zw\n",
        "pe_opt_none=none\n",
    );
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_asymmetric_option_str_results_match_llvm() {
    let temp = TempDir::new("extern-asymmetric-option-str-results");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStrOpt { pub tag: i64, pub ptr: i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CResStrOpt { pub tag: i64, pub inner: CStrOpt }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CResStrOptList { pub ptr: *mut CResStrOpt, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> Vec<u8> {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    bytes
}
fn make_rows(rows: &[CResStrOpt]) -> CResStrOptList {
    let ptr = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut CResStrOpt;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    CResStrOptList { ptr, len: rows.len() as i64 }
}
fn prepend(bytes: &[u8], byte: u8) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() + 1);
    out.push(byte);
    out.extend_from_slice(bytes);
    out
}
fn append(bytes: &[u8], byte: u8) -> Vec<u8> {
    let mut out = bytes.to_vec();
    out.push(byte);
    out
}
fn wrap_angle(bytes: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len() + 2);
    out.push(b'<');
    out.extend_from_slice(bytes);
    out.push(b'>');
    out
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_okp_make(which: i64) -> CResStrOpt {
    if which == 0 {
        let (ptr, len) = own_bytes(b"made!");
        return CResStrOpt { tag: 0, inner: CStrOpt { tag: 0, ptr, len } };
    }
    if which == 1 {
        return CResStrOpt { tag: 0, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } };
    }
    if which == 2 {
        let (ptr, len) = own_bytes(b"bad!");
        return CResStrOpt { tag: 4, inner: CStrOpt { tag: 7, ptr, len } };
    }
    let (ptr, len) = own_bytes(b"");
    CResStrOpt { tag: 9, inner: CStrOpt { tag: 7, ptr, len } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_okp_wrap(x: CResStrOpt) -> CResStrOpt {
    if x.tag == 0 {
        if x.inner.tag == 0 {
            let old = take_bytes(x.inner.ptr, x.inner.len);
            let (ptr, len) = own_bytes(&append(&old, b'!'));
            return CResStrOpt { tag: 7, inner: CStrOpt { tag: 0, ptr, len } };
        }
        let (ptr, len) = own_bytes(b"none");
        return CResStrOpt { tag: 3, inner: CStrOpt { tag: 0, ptr, len } };
    }
    let old = take_bytes(x.inner.ptr, x.inner.len);
    let (ptr, len) = own_bytes(&wrap_angle(&old));
    CResStrOpt { tag: 0, inner: CStrOpt { tag: 0, ptr, len } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_okp_code(x: CResStrOpt) -> i64 {
    if x.tag != 0 {
        return 100 + take_bytes(x.inner.ptr, x.inner.len).len() as i64;
    }
    if x.inner.tag != 0 {
        return -1;
    }
    take_bytes(x.inner.ptr, x.inner.len).len() as i64
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_okp_rows_make() -> CResStrOptList {
    let (pa, pb) = own_bytes(b"hi");
    let (qa, qb) = own_bytes(b"err");
    make_rows(&[
        CResStrOpt { tag: 0, inner: CStrOpt { tag: 0, ptr: pa, len: pb } },
        CResStrOpt { tag: 0, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } },
        CResStrOpt { tag: 9, inner: CStrOpt { tag: 7, ptr: qa, len: qb } },
    ])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_okp_rows_flip(xs: CResStrOptList) -> CResStrOptList {
    let rows: Vec<CResStrOpt> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr as *mut u8) };
    }
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        if row.tag != 0 {
            let old = take_bytes(row.inner.ptr, row.inner.len);
            let (ptr, len) = own_bytes(&wrap_angle(&old));
            out.push(CResStrOpt { tag: 0, inner: CStrOpt { tag: 0, ptr, len } });
        } else if row.inner.tag == 0 {
            let old = take_bytes(row.inner.ptr, row.inner.len);
            let (ptr, len) = own_bytes(&append(&old, b'!'));
            out.push(CResStrOpt { tag: 7, inner: CStrOpt { tag: 0, ptr, len } });
        } else {
            let (ptr, len) = own_bytes(b"none");
            out.push(CResStrOpt { tag: 7, inner: CStrOpt { tag: 0, ptr, len } });
        }
    }
    make_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_pe_make(which: i64) -> CResStrOpt {
    if which == 0 {
        let (ptr, len) = own_bytes(b"made!");
        return CResStrOpt { tag: 0, inner: CStrOpt { tag: 6, ptr, len } };
    }
    if which == 1 {
        let (ptr, len) = own_bytes(b"bad!");
        return CResStrOpt { tag: 8, inner: CStrOpt { tag: 0, ptr, len } };
    }
    if which == 2 {
        return CResStrOpt { tag: 3, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } };
    }
    let (ptr, len) = own_bytes(b"");
    CResStrOpt { tag: 0, inner: CStrOpt { tag: 6, ptr, len } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_pe_wrap(x: CResStrOpt) -> CResStrOpt {
    if x.tag == 0 {
        let old = take_bytes(x.inner.ptr, x.inner.len);
        let (ptr, len) = own_bytes(&append(&old, b'!'));
        return CResStrOpt { tag: 2, inner: CStrOpt { tag: 0, ptr, len } };
    }
    if x.inner.tag == 0 {
        let old = take_bytes(x.inner.ptr, x.inner.len);
        let (ptr, len) = own_bytes(&wrap_angle(&old));
        return CResStrOpt { tag: 0, inner: CStrOpt { tag: 6, ptr, len } };
    }
    let (ptr, len) = own_bytes(b"none");
    CResStrOpt { tag: 0, inner: CStrOpt { tag: 6, ptr, len } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_pe_code(x: CResStrOpt) -> i64 {
    if x.tag == 0 {
        return take_bytes(x.inner.ptr, x.inner.len).len() as i64;
    }
    if x.inner.tag == 0 {
        return 100 + take_bytes(x.inner.ptr, x.inner.len).len() as i64;
    }
    -2
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_pe_rows_make() -> CResStrOptList {
    let (pa, pb) = own_bytes(b"hi");
    let (qa, qb) = own_bytes(b"err");
    make_rows(&[
        CResStrOpt { tag: 0, inner: CStrOpt { tag: 4, ptr: pa, len: pb } },
        CResStrOpt { tag: 9, inner: CStrOpt { tag: 0, ptr: qa, len: qb } },
        CResStrOpt { tag: 4, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } },
    ])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_pe_rows_flip(xs: CResStrOptList) -> CResStrOptList {
    let rows: Vec<CResStrOpt> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr as *mut u8) };
    }
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        if row.tag == 0 {
            let old = take_bytes(row.inner.ptr, row.inner.len);
            let (ptr, len) = own_bytes(&append(&old, b'!'));
            out.push(CResStrOpt { tag: 8, inner: CStrOpt { tag: 0, ptr, len } });
        } else if row.inner.tag == 0 {
            let old = take_bytes(row.inner.ptr, row.inner.len);
            let (ptr, len) = own_bytes(&wrap_angle(&old));
            out.push(CResStrOpt { tag: 0, inner: CStrOpt { tag: 5, ptr, len } });
        } else {
            let (ptr, len) = own_bytes(b"none");
            out.push(CResStrOpt { tag: 0, inner: CStrOpt { tag: 5, ptr, len } });
        }
    }
    make_rows(&out)
}
"#,
    )
    .expect("write asymmetric option str result bridge");
    let bridge = temp.path().join("libocto_asymoptstrres_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_asym_optstrres.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_okp_make(which: Int) -> Result[Option[Str], Str]
    def rs_okp_wrap(x: Result[Option[Str], Str]) -> Result[Option[Str], Str]
    def rs_okp_code(x: Result[Option[Str], Str]) -> Int
    def rs_okp_rows_make() -> List[Result[Option[Str], Str]]
    def rs_okp_rows_flip(xs: List[Result[Option[Str], Str]]) -> List[Result[Option[Str], Str]]
    def rs_pe_make(which: Int) -> Result[Str, Option[Str]]
    def rs_pe_wrap(x: Result[Str, Option[Str]]) -> Result[Str, Option[Str]]
    def rs_pe_code(x: Result[Str, Option[Str]]) -> Int
    def rs_pe_rows_make() -> List[Result[Str, Option[Str]]]
    def rs_pe_rows_flip(xs: List[Result[Str, Option[Str]]]) -> List[Result[Str, Option[Str]]]

def show_okp(x: Result[Option[Str], Str]):
    match x:
        case Ok(inner):
            match inner:
                case Some(s):
                    print("ok:some:" + s)
                case None:
                    print("ok:none")
        case Err(s):
            print("err:plain:" + s)

def show_pe(x: Result[Str, Option[Str]]):
    match x:
        case Ok(s):
            print("ok:plain:" + s)
        case Err(inner):
            match inner:
                case Some(s):
                    print("err:some:" + s)
                case None:
                    print("err:none")

def show_okp_rows(rows: List[Result[Option[Str], Str]]):
    for i in 0..len(rows):
        r: Result[Option[Str], Str] = rows[i].clone()
        show_okp(r)

def show_pe_rows(rows: List[Result[Str, Option[Str]]]):
    for i in 0..len(rows):
        r: Result[Str, Option[Str]] = rows[i].clone()
        show_pe(r)

def main():
    for k in 0..4:
        show_okp(rs_okp_make(k))
        show_okp(rs_okp_make(k))
    show_okp(Ok(Some("a" + "b")))
    show_okp(Ok(None))
    show_okp(Err("c" + "d"))
    show_okp(rs_okp_wrap(Ok(Some("x"))))
    show_okp(rs_okp_wrap(Ok(None)))
    show_okp(rs_okp_wrap(Err("y")))
    print(rs_okp_code(Ok(Some("abcd"))))
    print(rs_okp_code(Ok(None)))
    print(rs_okp_code(Err("hello")))
    made: List[Result[Option[Str], Str]] = rs_okp_rows_make()
    show_okp_rows(made)
    rows: List[Result[Option[Str], Str]] = [Ok(Some("a" + "b")), Ok(None), Err("c" + "d")]
    flipped: List[Result[Option[Str], Str]] = rs_okp_rows_flip(rows)
    show_okp_rows(flipped)
    for k in 0..4:
        show_pe(rs_pe_make(k))
        show_pe(rs_pe_make(k))
    show_pe(Ok("a" + "b"))
    show_pe(Err(Some("c" + "d")))
    show_pe(Err(None))
    show_pe(rs_pe_wrap(Ok("x")))
    show_pe(rs_pe_wrap(Err(Some("y"))))
    show_pe(rs_pe_wrap(Err(None)))
    print(rs_pe_code(Ok("abcd")))
    print(rs_pe_code(Err(Some("hello"))))
    print(rs_pe_code(Err(None)))
    pmade: List[Result[Str, Option[Str]]] = rs_pe_rows_make()
    show_pe_rows(pmade)
    prows: List[Result[Str, Option[Str]]] = [Ok("a" + "b"), Err(Some("c" + "d")), Err(None)]
    pflipped: List[Result[Str, Option[Str]]] = rs_pe_rows_flip(prows)
    show_pe_rows(pflipped)
"#,
    )
    .expect("write extern asymmetric option str result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = concat!(
        "ok:some:made!\n",
        "ok:some:made!\n",
        "ok:none\n",
        "ok:none\n",
        "err:plain:bad!\n",
        "err:plain:bad!\n",
        "err:plain:\n",
        "err:plain:\n",
        "ok:some:ab\n",
        "ok:none\n",
        "err:plain:cd\n",
        "err:plain:x!\n",
        "err:plain:none\n",
        "ok:some:<y>\n",
        "4\n",
        "-1\n",
        "105\n",
        "ok:some:hi\n",
        "ok:none\n",
        "err:plain:err\n",
        "err:plain:ab!\n",
        "err:plain:none\n",
        "ok:some:<cd>\n",
        "ok:plain:made!\n",
        "ok:plain:made!\n",
        "err:some:bad!\n",
        "err:some:bad!\n",
        "err:none\n",
        "err:none\n",
        "ok:plain:\n",
        "ok:plain:\n",
        "ok:plain:ab\n",
        "err:some:cd\n",
        "err:none\n",
        "err:some:x!\n",
        "ok:plain:<y>\n",
        "ok:plain:none\n",
        "4\n",
        "105\n",
        "-2\n",
        "ok:plain:hi\n",
        "err:some:err\n",
        "err:none\n",
        "err:some:ab!\n",
        "ok:plain:<cd>\n",
        "ok:plain:none\n",
    );
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_extern_c_str_result_options_match_llvm() {
    let temp = TempDir::new("extern-str-result-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CRes { pub tag: i64, pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptRes { pub tag: i64, pub inner: CRes }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptResList { pub ptr: *mut COptRes, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(a: i64, b: i64) -> Vec<u8> {
    let bytes = if b == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(a as *const u8, b as usize) }.to_vec()
    };
    unsafe { octo_free(a as *mut u8) };
    bytes
}
fn opt(tag: i64, inner: CRes) -> COptRes {
    COptRes { tag, inner }
}
fn none_raw() -> COptRes {
    opt(7, CRes { tag: 9, a: 11, b: 13 })
}
fn make_rows(rows: &[COptRes]) -> COptResList {
    let ptr = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut COptRes;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptResList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_make(which: i64) -> COptRes {
    if which == 0 {
        let (a, b) = own_bytes(b"made!");
        return opt(0, CRes { tag: 0, a, b });
    }
    if which == 1 {
        let (a, b) = own_bytes(b"bad?");
        return opt(0, CRes { tag: 5, a, b });
    }
    none_raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_wrap(x: COptRes) -> COptRes {
    if x.tag != 0 {
        return none_raw();
    }
    let old = take_bytes(x.inner.a, x.inner.b);
    if x.inner.tag == 0 {
        let mut out = old;
        out.push(b'!');
        let (a, b) = own_bytes(&out);
        return opt(0, CRes { tag: 7, a, b });
    }
    let mut out = Vec::with_capacity(old.len() + 2);
    out.push(b'[');
    out.extend_from_slice(&old);
    out.push(b']');
    let (a, b) = own_bytes(&out);
    opt(0, CRes { tag: 0, a, b })
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_len(x: COptRes) -> i64 {
    if x.tag != 0 {
        return -1;
    }
    take_bytes(x.inner.a, x.inner.b).len() as i64
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_rows_make() -> COptResList {
    let (pa, pb) = own_bytes(b"hi");
    let (qa, qb) = own_bytes(b"err");
    let mut rows = [
        opt(0, CRes { tag: 0, a: pa, b: pb }),
        opt(0, CRes { tag: 9, a: qa, b: qb }),
        none_raw(),
    ];
    rows[1].inner.tag = 9;
    make_rows(&rows)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_rows_flip(xs: COptResList) -> COptResList {
    let mut out = Vec::with_capacity(xs.len as usize);
    for index in 0..xs.len as usize {
        let row = unsafe { *xs.ptr.add(index) };
        if row.tag != 0 {
            let (a, b) = own_bytes(b"n");
            out.push(opt(0, CRes { tag: 0, a, b }));
        } else {
            let old = take_bytes(row.inner.a, row.inner.b);
            if row.inner.tag == 0 {
                let mut bytes = old;
                bytes.push(b'!');
                let (a, b) = own_bytes(&bytes);
                out.push(opt(0, CRes { tag: 4, a, b }));
            } else {
                let mut bytes = Vec::with_capacity(old.len() + 2);
                bytes.push(b'<');
                bytes.extend_from_slice(&old);
                bytes.push(b'>');
                let (a, b) = own_bytes(&bytes);
                out.push(opt(0, CRes { tag: 0, a, b }));
            }
        }
    }
    unsafe { octo_free(xs.ptr as *mut u8) };
    make_rows(&out)
}
"#,
    )
    .expect("write str result option bridge");
    let bridge = temp.path().join("libocto_optstrres_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_optstrres.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_optstrres_make(which: Int) -> Option[Result[Str, Str]]
    def rs_optstrres_wrap(x: Option[Result[Str, Str]]) -> Option[Result[Str, Str]]
    def rs_optstrres_len(x: Option[Result[Str, Str]]) -> Int
    def rs_optstrres_rows_make() -> List[Option[Result[Str, Str]]]
    def rs_optstrres_rows_flip(xs: List[Option[Result[Str, Str]]]) -> List[Option[Result[Str, Str]]]

def show(x: Option[Result[Str, Str]]):
    match x:
        case Some(r):
            match r:
                case Ok(s):
                    print("ok:" + s)
                case Err(s):
                    print("err:" + s)
        case None:
            print("none")

def show_rows(rows: List[Option[Result[Str, Str]]]):
    for i in 0..len(rows):
        r: Option[Result[Str, Str]] = rows[i].clone()
        show(r)

def main():
    for k in 0..3:
        show(rs_optstrres_make(k))
        show(rs_optstrres_make(k))
    show(Some(Ok("a" + "b")))
    show(Some(Err("c" + "d")))
    show(None)
    show(rs_optstrres_wrap(Some(Ok("x"))))
    show(rs_optstrres_wrap(Some(Err("y"))))
    show(rs_optstrres_wrap(None))
    print(rs_optstrres_len(Some(Ok("abcd"))))
    print(rs_optstrres_len(Some(Err("hello"))))
    print(rs_optstrres_len(None))
    made: List[Option[Result[Str, Str]]] = rs_optstrres_rows_make()
    show_rows(made)
    rows: List[Option[Result[Str, Str]]] = [Some(Ok("a" + "b")), Some(Err("c" + "d")), None]
    flipped: List[Option[Result[Str, Str]]] = rs_optstrres_rows_flip(rows)
    show_rows(flipped)
"#,
    )
    .expect("write extern str result option fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = concat!(
        "ok:made!\n",
        "ok:made!\n",
        "err:bad?\n",
        "err:bad?\n",
        "none\n",
        "none\n",
        "ok:ab\n",
        "err:cd\n",
        "none\n",
        "err:x!\n",
        "ok:[y]\n",
        "none\n",
        "4\n",
        "5\n",
        "-1\n",
        "ok:hi\n",
        "err:err\n",
        "none\n",
        "err:ab!\n",
        "ok:<cd>\n",
        "ok:n\n",
    );
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_extern_c_option_str_result_options_match_llvm() {
    let temp = TempDir::new("extern-option-str-results");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStrOpt { pub tag: i64, pub ptr: i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CResStrOpt { pub tag: i64, pub inner: CStrOpt }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CResStrOptList { pub ptr: *mut CResStrOpt, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CResStrOptGrid { pub ptr: *mut CResStrOptList, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptResList { pub tag: i64, pub value: CResStrOptList }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> Vec<u8> {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    bytes
}
fn make_rows(rows: &[CResStrOpt]) -> CResStrOptList {
    let ptr = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut CResStrOpt;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    CResStrOptList { ptr, len: rows.len() as i64 }
}
fn flip_one(row: CResStrOpt) -> CResStrOpt {
    if row.tag != 0 {
        if row.inner.tag != 0 {
            return CResStrOpt { tag: 0, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } };
        }
        let old = take_bytes(row.inner.ptr, row.inner.len);
        let mut out = Vec::with_capacity(old.len() + 2);
        out.push(b'<');
        out.extend_from_slice(&old);
        out.push(b'>');
        let (ptr, len) = own_bytes(&out);
        return CResStrOpt { tag: 0, inner: CStrOpt { tag: 0, ptr, len } };
    }
    if row.inner.tag != 0 {
        return CResStrOpt { tag: 2, inner: CStrOpt { tag: 7, ptr: 11, len: 13 } };
    }
    let mut old = take_bytes(row.inner.ptr, row.inner.len);
    old.push(b'!');
    let (ptr, len) = own_bytes(&old);
    CResStrOpt { tag: 7, inner: CStrOpt { tag: 0, ptr, len } }
}
fn flip_rows(list: CResStrOptList) -> CResStrOptList {
    let rows: Vec<CResStrOpt> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    let out = rows.iter().map(|row| flip_one(*row)).collect::<Vec<_>>();
    make_rows(&out)
}
fn rows_code(list: CResStrOptList) -> i64 {
    let rows: Vec<CResStrOpt> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    let mut total = 0;
    for row in rows {
        if row.tag == 0 {
            if row.inner.tag == 0 {
                total += take_bytes(row.inner.ptr, row.inner.len).len() as i64;
            } else {
                total += 10;
            }
        } else if row.inner.tag == 0 {
            total += 100 + take_bytes(row.inner.ptr, row.inner.len).len() as i64;
        } else {
            total += 1000;
        }
    }
    total
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_make(which: i64) -> CResStrOpt {
    if which == 0 {
        let (ptr, len) = own_bytes(b"made!");
        return CResStrOpt { tag: 0, inner: CStrOpt { tag: 0, ptr, len } };
    }
    if which == 1 {
        return CResStrOpt { tag: 0, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } };
    }
    if which == 2 {
        let (ptr, len) = own_bytes(b"bad?");
        return CResStrOpt { tag: 9, inner: CStrOpt { tag: 0, ptr, len } };
    }
    CResStrOpt { tag: 4, inner: CStrOpt { tag: 9, ptr: 11, len: 13 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_wrap(x: CResStrOpt) -> CResStrOpt {
    flip_one(x)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_code(x: CResStrOpt) -> i64 {
    if x.tag != 0 {
        if x.inner.tag != 0 {
            return -2;
        }
        return 100 + take_bytes(x.inner.ptr, x.inner.len).len() as i64;
    }
    if x.inner.tag != 0 {
        return -1;
    }
    take_bytes(x.inner.ptr, x.inner.len).len() as i64
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_rows_make() -> CResStrOptList {
    let (pa, pb) = own_bytes(b"hi");
    let (qa, qb) = own_bytes(b"err");
    make_rows(&[
        CResStrOpt { tag: 0, inner: CStrOpt { tag: 0, ptr: pa, len: pb } },
        CResStrOpt { tag: 0, inner: CStrOpt { tag: 9, ptr: 11, len: 13 } },
        CResStrOpt { tag: 9, inner: CStrOpt { tag: 0, ptr: qa, len: qb } },
        CResStrOpt { tag: 4, inner: CStrOpt { tag: 9, ptr: 11, len: 13 } },
    ])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_rows_flip(xs: CResStrOptList) -> CResStrOptList {
    flip_rows(xs)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_nested_flip(xs: CResStrOptGrid) -> CResStrOptGrid {
    let groups: Vec<CResStrOptList> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr as *mut u8) };
    }
    let flipped = groups
        .iter()
        .map(|group| flip_rows(*group))
        .collect::<Vec<_>>();
    let ptr = unsafe { octo_alloc((flipped.len() * 16) as i64) } as *mut CResStrOptList;
    for (index, group) in flipped.iter().enumerate() {
        unsafe { ptr.add(index).write(*group) };
    }
    CResStrOptGrid { ptr, len: flipped.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_nested_code(xs: CResStrOptGrid) -> i64 {
    let groups: Vec<CResStrOptList> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr as *mut u8) };
    }
    groups.iter().map(|group| rows_code(*group)).sum()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_opt_list_flip(x: COptResList) -> COptResList {
    if x.tag != 0 {
        return COptResList {
            tag: 3,
            value: CResStrOptList { ptr: std::ptr::null_mut(), len: 0 },
        };
    }
    COptResList { tag: 0, value: flip_rows(x.value) }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optstrres_opt_list_code(x: COptResList) -> i64 {
    if x.tag != 0 {
        return -1;
    }
    rows_code(x.value)
}
"#,
    )
    .expect("write option str result bridge");
    let bridge = temp.path().join("libocto_optstrres_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_optstrres.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_optstrres_make(which: Int) -> Result[Option[Str], Option[Str]]
    def rs_optstrres_wrap(x: Result[Option[Str], Option[Str]]) -> Result[Option[Str], Option[Str]]
    def rs_optstrres_code(x: Result[Option[Str], Option[Str]]) -> Int
    def rs_optstrres_rows_make() -> List[Result[Option[Str], Option[Str]]]
    def rs_optstrres_rows_flip(xs: List[Result[Option[Str], Option[Str]]]) -> List[Result[Option[Str], Option[Str]]]
    def rs_optstrres_nested_flip(xs: List[List[Result[Option[Str], Option[Str]]]]) -> List[List[Result[Option[Str], Option[Str]]]]
    def rs_optstrres_nested_code(xs: List[List[Result[Option[Str], Option[Str]]]]) -> Int
    def rs_optstrres_opt_list_flip(x: Option[List[Result[Option[Str], Option[Str]]]]) -> Option[List[Result[Option[Str], Option[Str]]]]
    def rs_optstrres_opt_list_code(x: Option[List[Result[Option[Str], Option[Str]]]]) -> Int

def show(x: Result[Option[Str], Option[Str]]):
    match x:
        case Ok(inner):
            match inner:
                case Some(s):
                    print("ok:" + s)
                case None:
                    print("ok:none")
        case Err(inner):
            match inner:
                case Some(s):
                    print("err:" + s)
                case None:
                    print("err:none")

def show_rows(rows: List[Result[Option[Str], Option[Str]]]):
    for i in 0..len(rows):
        r: Result[Option[Str], Option[Str]] = rows[i].clone()
        show(r)

def main():
    for k in 0..4:
        show(rs_optstrres_make(k))
        show(rs_optstrres_make(k))
    show(Ok(Some("a" + "b")))
    show(Ok(None))
    show(Err(Some("c" + "d")))
    show(Err(None))
    show(rs_optstrres_wrap(Ok(Some("x"))))
    show(rs_optstrres_wrap(Ok(None)))
    show(rs_optstrres_wrap(Err(Some("y"))))
    show(rs_optstrres_wrap(Err(None)))
    print(rs_optstrres_code(Ok(Some("abcd"))))
    print(rs_optstrres_code(Ok(None)))
    print(rs_optstrres_code(Err(Some("hello"))))
    print(rs_optstrres_code(Err(None)))
    made: List[Result[Option[Str], Option[Str]]] = rs_optstrres_rows_make()
    show_rows(made)
    rows: List[Result[Option[Str], Option[Str]]] = [Ok(Some("a" + "b")), Ok(None), Err(Some("c" + "d")), Err(None)]
    flipped: List[Result[Option[Str], Option[Str]]] = rs_optstrres_rows_flip(rows)
    show_rows(flipped)
    grid: List[List[Result[Option[Str], Option[Str]]]] = [[Ok(Some("pq")), Err(None)], []]
    fg: List[List[Result[Option[Str], Option[Str]]]] = rs_optstrres_nested_flip(grid)
    print(rs_optstrres_nested_code(fg))
    opt: Option[List[Result[Option[Str], Option[Str]]]] = Some([Ok(Some("xyz")), Err(Some("e"))])
    fo: Option[List[Result[Option[Str], Option[Str]]]] = rs_optstrres_opt_list_flip(opt)
    print(rs_optstrres_opt_list_code(fo))
    none_opt: Option[List[Result[Option[Str], Option[Str]]]] = None
    fnone: Option[List[Result[Option[Str], Option[Str]]]] = rs_optstrres_opt_list_flip(none_opt)
    print(rs_optstrres_opt_list_code(fnone))
"#,
    )
    .expect("write extern option str result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = concat!(
        "ok:made!\n",
        "ok:made!\n",
        "ok:none\n",
        "ok:none\n",
        "err:bad?\n",
        "err:bad?\n",
        "err:none\n",
        "err:none\n",
        "ok:ab\n",
        "ok:none\n",
        "err:cd\n",
        "err:none\n",
        "err:x!\n",
        "err:none\n",
        "ok:<y>\n",
        "ok:none\n",
        "4\n",
        "-1\n",
        "105\n",
        "-2\n",
        "ok:hi\n",
        "ok:none\n",
        "err:err\n",
        "err:none\n",
        "err:ab!\n",
        "err:none\n",
        "ok:<cd>\n",
        "ok:none\n",
        "113\n",
        "107\n",
        "-1\n",
    );
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_nested_str_option_values_and_lists() {
    let temp = TempDir::new("library-nested-str-option-values-lists");
    let source = temp.path().join("owned_nested_str_option.octo");
    fs::write(
        &source,
        r#"export "C" def optoptstr_echo(x: Option[Option[Str]]) -> Option[Option[Str]]:
    return x

export "C" def optoptstr_make(which: Int) -> Option[Option[Str]]:
    if which == 0:
        return Some(Some("in" + "!"))
    if which == 1:
        return Some(None)
    return None

export "C" def optoptstr_wrap(x: Option[Option[Str]]) -> Option[Option[Str]]:
    match x:
        case Some(inner):
            match inner:
                case Some(s):
                    return Some(Some("<" + s + ">"))
                case None:
                    return Some(None)
        case None:
            return None

export "C" def optoptstr_len(x: Option[Option[Str]]) -> Int:
    match x:
        case Some(inner):
            match inner:
                case Some(s):
                    return len(s)
                case None:
                    return -2
        case None:
            return -1

export "C" def optoptstr_rows_echo(xs: List[Option[Option[Str]]]) -> List[Option[Option[Str]]]:
    return xs

export "C" def optoptstr_rows_make() -> List[Option[Option[Str]]]:
    rows: List[Option[Option[Str]]] = [Some(Some("a" + "b")), Some(None), None]
    return rows

export "C" def optoptstr_rows_score(xs: List[Option[Option[Str]]]) -> Int:
    total = 0
    for i in 0..len(xs):
        r: Option[Option[Str]] = xs[i].clone()
        match r:
            case Some(inner):
                match inner:
                    case Some(s):
                        total += len(s)
                    case None:
                        total += 100
            case None:
                total += 10
    return total
"#,
    )
    .expect("write nested str option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("liboptoptstrown.a");
    let llvm_archive = temp.path().join("liboptoptstrllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct COptStr { tag: i64, ptr: i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptOptStr { tag: i64, inner: COptStr }
#[repr(C)]
struct COptOptStrList { ptr: *mut COptOptStr, len: i64 }
unsafe extern "C" {
    fn optoptstr_echo(x: COptOptStr) -> COptOptStr;
    fn optoptstr_make(which: i64) -> COptOptStr;
    fn optoptstr_wrap(x: COptOptStr) -> COptOptStr;
    fn optoptstr_len(x: COptOptStr) -> i64;
    fn optoptstr_rows_echo(xs: COptOptStrList) -> COptOptStrList;
    fn optoptstr_rows_make() -> COptOptStrList;
    fn optoptstr_rows_score(xs: COptOptStrList) -> i64;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> String {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    String::from_utf8(bytes).expect("utf-8")
}
fn some_some(bytes: &[u8]) -> COptOptStr {
    let (ptr, len) = own_bytes(bytes);
    COptOptStr { tag: 0, inner: COptStr { tag: 0, ptr, len } }
}
fn some_none() -> COptOptStr {
    COptOptStr { tag: 0, inner: COptStr { tag: 1, ptr: 0, len: 0 } }
}
fn none_garbage() -> COptOptStr {
    COptOptStr { tag: 3, inner: COptStr { tag: 2, ptr: 99, len: 77 } }
}
fn show(value: COptOptStr) -> String {
    if value.tag != 0 {
        return format!("none:{},{},{}", value.inner.tag, value.inner.ptr, value.inner.len);
    }
    if value.inner.tag == 0 {
        format!("some(some:{})", take_bytes(value.inner.ptr, value.inner.len))
    } else {
        format!("some(none:{}:{},{})", value.inner.tag, value.inner.ptr, value.inner.len)
    }
}
fn alloc_rows(rows: &[COptOptStr]) -> COptOptStrList {
    let ptr = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut COptOptStr;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptOptStrList { ptr, len: rows.len() as i64 }
}
fn take_rows(list: COptOptStrList) -> String {
    let rows: Vec<COptOptStr> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    let rendered = rows.iter().map(|row| show(*row)).collect::<Vec<_>>().join(";");
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rendered
}
fn main() {
    unsafe {
        println!("echo_some={}", show(optoptstr_echo(some_some(b"hi"))));
        println!("echo_inner_none={}", show(optoptstr_echo(some_none())));
        println!("echo_none={}", show(optoptstr_echo(none_garbage())));
        for which in 0..3 {
            println!("m{}={}", which, show(optoptstr_make(which)));
        }
        println!("wrap_some={}", show(optoptstr_wrap(some_some(b"x"))));
        println!("wrap_inner_none={}", show(optoptstr_wrap(some_none())));
        println!("wrap_none={}", show(optoptstr_wrap(none_garbage())));
        println!("len_some={}", optoptstr_len(some_some(b"abc")));
        println!("len_inner_none={}", optoptstr_len(some_none()));
        println!("len_none={}", optoptstr_len(none_garbage()));
        let rows_in = alloc_rows(&[
            some_some(b"ab"),
            some_none(),
            none_garbage(),
        ]);
        println!("rows_echo={}", take_rows(optoptstr_rows_echo(rows_in)));
        println!("rows_make={}", take_rows(optoptstr_rows_make()));
        let rows_score = alloc_rows(&[
            some_some(b"ab"),
            some_none(),
            none_garbage(),
        ]);
        println!("rows_score={}", optoptstr_rows_score(rows_score));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write nested str option host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=optoptstrown", "host-owned");
    let llvm_host = compile_host("static=optoptstrllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = concat!(
        "echo_some=some(some:hi)\n",
        "echo_inner_none=some(none:1:0,0)\n",
        "echo_none=none:0,0,0\n",
        "m0=some(some:in!)\n",
        "m1=some(none:1:0,0)\n",
        "m2=none:0,0,0\n",
        "wrap_some=some(some:<x>)\n",
        "wrap_inner_none=some(none:1:0,0)\n",
        "wrap_none=none:0,0,0\n",
        "len_some=3\n",
        "len_inner_none=-2\n",
        "len_none=-1\n",
        "rows_echo=some(some:ab);some(none:1:0,0);none:0,0,0\n",
        "rows_make=some(some:ab);some(none:1:0,0);none:0,0,0\n",
        "rows_score=112\n",
    );
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_nested_str_options_match_llvm() {
    let temp = TempDir::new("extern-nested-str-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptStr { pub tag: i64, pub ptr: i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptOptStr { pub tag: i64, pub inner: COptStr }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptOptStrList { pub ptr: *mut COptOptStr, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> Vec<u8> {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    bytes
}
fn opt(tag: i64, inner: COptStr) -> COptOptStr {
    COptOptStr { tag, inner }
}
fn some_some(bytes: &[u8]) -> COptOptStr {
    let (ptr, len) = own_bytes(bytes);
    opt(0, COptStr { tag: 0, ptr, len })
}
fn some_none() -> COptOptStr {
    opt(0, COptStr { tag: 1, ptr: 0, len: 0 })
}
fn none_raw() -> COptOptStr {
    opt(7, COptStr { tag: 9, ptr: 11, len: 13 })
}
fn make_rows(rows: &[COptOptStr]) -> COptOptStrList {
    let ptr = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut COptOptStr;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptOptStrList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optoptstr_make(which: i64) -> COptOptStr {
    if which == 0 {
        return some_some(b"made!");
    }
    if which == 1 {
        return some_none();
    }
    none_raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optoptstr_wrap(x: COptOptStr) -> COptOptStr {
    if x.tag != 0 {
        return none_raw();
    }
    if x.inner.tag != 0 {
        return some_none();
    }
    let old = take_bytes(x.inner.ptr, x.inner.len);
    let mut out = Vec::with_capacity(old.len() + 2);
    out.push(b'[');
    out.extend_from_slice(&old);
    out.push(b']');
    some_some(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optoptstr_len(x: COptOptStr) -> i64 {
    if x.tag != 0 {
        return -1;
    }
    if x.inner.tag != 0 {
        return -2;
    }
    take_bytes(x.inner.ptr, x.inner.len).len() as i64
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optoptstr_rows_make() -> COptOptStrList {
    let rows = [some_some(b"hi"), some_none(), none_raw()];
    make_rows(&rows)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_optoptstr_rows_flip(xs: COptOptStrList) -> COptOptStrList {
    let mut out = Vec::with_capacity(xs.len as usize);
    for index in 0..xs.len as usize {
        let row = unsafe { *xs.ptr.add(index) };
        if row.tag != 0 {
            out.push(some_some(b"n"));
        } else if row.inner.tag != 0 {
            out.push(some_none());
        } else {
            let old = take_bytes(row.inner.ptr, row.inner.len);
            let mut bytes = Vec::with_capacity(old.len() + 2);
            bytes.push(b'<');
            bytes.extend_from_slice(&old);
            bytes.push(b'>');
            out.push(some_some(&bytes));
        }
    }
    unsafe { octo_free(xs.ptr as *mut u8) };
    make_rows(&out)
}
"#,
    )
    .expect("write nested str option bridge");
    let bridge = temp.path().join("libocto_optoptstr_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_optoptstr.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_optoptstr_make(which: Int) -> Option[Option[Str]]
    def rs_optoptstr_wrap(x: Option[Option[Str]]) -> Option[Option[Str]]
    def rs_optoptstr_len(x: Option[Option[Str]]) -> Int
    def rs_optoptstr_rows_make() -> List[Option[Option[Str]]]
    def rs_optoptstr_rows_flip(xs: List[Option[Option[Str]]]) -> List[Option[Option[Str]]]

def show(x: Option[Option[Str]]):
    match x:
        case Some(inner):
            match inner:
                case Some(s):
                    print("some:" + s)
                case None:
                    print("some:none")
        case None:
            print("none")

def show_rows(rows: List[Option[Option[Str]]]):
    for i in 0..len(rows):
        r: Option[Option[Str]] = rows[i].clone()
        show(r)

def main():
    for k in 0..3:
        show(rs_optoptstr_make(k))
        show(rs_optoptstr_make(k))
    show(Some(Some("a" + "b")))
    show(Some(None))
    show(None)
    show(rs_optoptstr_wrap(Some(Some("x"))))
    show(rs_optoptstr_wrap(Some(None)))
    show(rs_optoptstr_wrap(None))
    print(rs_optoptstr_len(Some(Some("abcd"))))
    print(rs_optoptstr_len(Some(None)))
    print(rs_optoptstr_len(None))
    made: List[Option[Option[Str]]] = rs_optoptstr_rows_make()
    show_rows(made)
    rows: List[Option[Option[Str]]] = [Some(Some("a" + "b")), Some(None), None]
    flipped: List[Option[Option[Str]]] = rs_optoptstr_rows_flip(rows)
    show_rows(flipped)
"#,
    )
    .expect("write extern nested str option fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = concat!(
        "some:made!\n",
        "some:made!\n",
        "some:none\n",
        "some:none\n",
        "none\n",
        "none\n",
        "some:ab\n",
        "some:none\n",
        "none\n",
        "some:[x]\n",
        "some:none\n",
        "none\n",
        "4\n",
        "-2\n",
        "-1\n",
        "some:hi\n",
        "some:none\n",
        "none\n",
        "some:<ab>\n",
        "some:none\n",
        "some:n\n",
    );
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_enum_option_lists() {
    let temp = TempDir::new("library-scalar-enum-option-lists");
    let source = temp.path().join("owned_scalar_enum_option_lists.octo");
    fs::write(
        &source,
        r#"enum Shape:
    Dot
    Circle(Int)
    Flag(Bool)

enum Unit:
    A
    B

export "C" def echo_opts(xs: List[Option[Shape]]) -> List[Option[Shape]]:
    return xs

export "C" def make_opts() -> List[Option[Shape]]:
    rows: List[Option[Shape]] = [Some(Shape.Flag(True)), None]
    return rows

export "C" def echo_res(xs: List[Result[Shape, Unit]]) -> List[Result[Shape, Unit]]:
    return xs

export "C" def make_res() -> List[Result[Shape, Unit]]:
    rows: List[Result[Shape, Unit]] = [Ok(Shape.Circle(5)), Err(Unit.B)]
    return rows

export "C" def echo_nested(xs: List[List[Option[Shape]]]) -> List[List[Option[Shape]]]:
    return xs

export "C" def opt_wrap(x: Option[List[Option[Shape]]]) -> Option[List[Option[Shape]]]:
    return x
"#,
    )
    .expect("write scalar enum option/result list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libenumoptlistown.a");
    let llvm_archive = temp.path().join("libenumoptlistllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CMono { tag: i64, a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionList { tag: i64, list: CList }
unsafe extern "C" {
    fn echo_opts(xs: CList) -> CList;
    fn make_opts() -> CList;
    fn echo_res(xs: CList) -> CList;
    fn make_res() -> CList;
    fn echo_nested(xs: CList) -> CList;
    fn opt_wrap(x: COptionList) -> COptionList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_mono_rows(rows: &[[i64; 3]]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * 24) as *mut CMono).write(CMono {
                tag: row[0],
                a: row[1],
                b: row[2],
            })
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn take_mono_rows(list: CList) -> Vec<[i64; 3]> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CMono, list.len as usize) }
            .iter()
            .map(|row| [row.tag, row.a, row.b])
            .collect()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn show(rows: &[[i64; 3]]) -> String {
    rows.iter()
        .map(|row| format!("{}:[{},{}]", row[0], row[1], row[2]))
        .collect::<Vec<_>>()
        .join(";")
}
fn alloc_nested_mono(groups: &[&[[i64; 3]]]) -> CList {
    let ptr = unsafe { octo_alloc((groups.len() * 16) as i64) };
    for (index, group) in groups.iter().enumerate() {
        let inner = alloc_mono_rows(group);
        unsafe { (ptr.add(index * 16) as *mut CList).write(inner) };
    }
    CList { ptr, len: groups.len() as i64 }
}
fn take_nested(list: CList) -> String {
    let groups = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CList, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    groups
        .iter()
        .map(|group| format!("{}:{}", group.len, show(&take_mono_rows(*group))))
        .collect::<Vec<_>>()
        .join("|")
}
fn main() {
    unsafe {
        println!(
            "opts={}",
            show(&take_mono_rows(echo_opts(alloc_mono_rows(&[
                [0, 1, 5],
                [0, 2, 7],
                [0, 0, 99],
                [9, 2, 7],
                [0, 42, 7],
                [0, 1, -2]
            ]))))
        );
        println!("opts_make={}", show(&take_mono_rows(make_opts())));
        println!(
            "res={}",
            show(&take_mono_rows(echo_res(alloc_mono_rows(&[
                [0, 1, 4],
                [0, 2, 0],
                [5, 1, 9],
                [0, 9, 1],
                [1, 9, 1]
            ]))))
        );
        println!("res_make={}", show(&take_mono_rows(make_res())));
        println!(
            "nested={}",
            take_nested(echo_nested(alloc_nested_mono(&[
                &[[0, 1, 5], [7, 2, 2]],
                &[[0, 2, 0]]
            ])))
        );
        let wrapped = opt_wrap(COptionList {
            tag: 0,
            list: alloc_mono_rows(&[[0, 0, 0], [9, 1, 2]]),
        });
        println!(
            "opt_some={}:{}:{}",
            wrapped.tag,
            wrapped.list.len,
            show(&take_mono_rows(wrapped.list))
        );
        let wrapped_none = opt_wrap(COptionList {
            tag: 5,
            list: CList { ptr: std::ptr::null_mut(), len: 0 },
        });
        println!(
            "opt_none={}:{}:{}",
            wrapped_none.tag,
            wrapped_none.list.len,
            show(&take_mono_rows(wrapped_none.list))
        );
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar enum option/result list host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=enumoptlistown", "host-owned");
    let llvm_host = compile_host("static=enumoptlistllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "opts=0:[1,5];0:[2,1];0:[0,0];1:[0,0];0:[2,1];0:[1,-2]\nopts_make=0:[2,1];1:[0,0]\nres=0:[1,4];0:[2,0];1:[1,0];0:[2,1];1:[1,0]\nres_make=0:[1,5];1:[1,0]\nnested=2:0:[1,5];1:[0,0]|1:0:[2,0]\nopt_some=0:2:0:[0,0];1:[0,0]\nopt_none=1:0:\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_enum_option_lists_match_llvm() {
    let temp = TempDir::new("extern-scalar-enum-option-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMono { pub tag: i64, pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn read_rows(list: CList) -> Vec<CMono> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CMono, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn write_rows(rows: &[CMono]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * 24) as *mut CMono).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn mono(tag: i64, a: i64, b: i64) -> CMono {
    CMono { tag, a, b }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opts_next(xs: CList) -> CList {
    let out: Vec<CMono> = read_rows(xs)
        .into_iter()
        .map(|row| {
            if row.tag != 0 {
                mono(1, 0, 0)
            } else if row.a == 0 {
                mono(0, 1, row.b + 1)
            } else if row.a == 1 {
                mono(0, 2, if row.b > 0 { 1 } else { 0 })
            } else if row.b != 0 {
                mono(0, 1, 10)
            } else {
                mono(0, 0, 0)
            }
        })
        .collect();
    write_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opts_make() -> CList {
    write_rows(&[mono(0, 2, 5), mono(9, 1, 7)])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_next(xs: CList) -> CList {
    let out: Vec<CMono> = read_rows(xs)
        .into_iter()
        .map(|row| {
            if row.tag == 0 {
                if row.a == 0 {
                    mono(1, 1, 0)
                } else if row.a == 1 {
                    mono(1, if row.b > 0 { 1 } else { 0 }, 0)
                } else if row.b != 0 {
                    mono(0, 0, 0)
                } else {
                    mono(0, 2, 1)
                }
            } else if row.a == 0 {
                mono(0, 1, 7)
            } else {
                mono(0, 2, 1)
            }
        })
        .collect();
    write_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_make() -> CList {
    write_rows(&[mono(0, 1, 3), mono(7, 1, 9)])
}
"#,
    )
    .expect("write scalar enum option/result list bridge");
    let bridge = temp
        .path()
        .join("libocto_scalar_enum_option_list_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_enum_option_lists.octo");
    fs::write(
        &source,
        r#"enum Shape:
    Dot
    Circle(Int)
    Flag(Bool)

enum Unit:
    A
    B

extern "C":
    def rs_opts_next(xs: List[Option[Shape]]) -> List[Option[Shape]]
    def rs_opts_make() -> List[Option[Shape]]
    def rs_res_next(xs: List[Result[Shape, Unit]]) -> List[Result[Shape, Unit]]
    def rs_res_make() -> List[Result[Shape, Unit]]

def shape_value(s: Shape) -> Int:
    match s:
        case Shape.Dot:
            return -7
        case Shape.Circle(v):
            return v
        case Shape.Flag(b):
            if b:
                return -2
            return -1

def unit_value(u: Unit) -> Int:
    match u:
        case Unit.A:
            return -3
        case Unit.B:
            return -4

def main():
    in1: List[Option[Shape]] = [Some(Shape.Circle(4)), None, Some(Shape.Dot), Some(Shape.Flag(False))]
    a: List[Option[Shape]] = rs_opts_next(in1)
    print(len(a))
    for i in 0..len(a):
        match a[i]:
            case Some(s):
                print(shape_value(s))
            case None:
                print(99)
    b: List[Option[Shape]] = rs_opts_make()
    for i in 0..len(b):
        match b[i]:
            case Some(s):
                print(shape_value(s))
            case None:
                print(99)
    in2: List[Result[Shape, Unit]] = [Ok(Shape.Circle(3)), Ok(Shape.Flag(True)), Err(Unit.A)]
    r: List[Result[Shape, Unit]] = rs_res_next(in2)
    print(len(r))
    for i in 0..len(r):
        match r[i]:
            case Ok(s):
                print(shape_value(s))
            case Err(u):
                print(unit_value(u))
    m: List[Result[Shape, Unit]] = rs_res_make()
    for i in 0..len(m):
        match m[i]:
            case Ok(s):
                print(shape_value(s))
            case Err(u):
                print(unit_value(u))
"#,
    )
    .expect("write extern scalar enum option/result list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "4\n-2\n99\n1\n-7\n-2\n99\n3\n-4\n-7\n7\n3\n-4\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_enum_builtin_payload_lists() {
    let temp = TempDir::new("library-scalar-enum-builtin-payload-lists");
    let source = temp
        .path()
        .join("owned_scalar_enum_builtin_payload_lists.octo");
    fs::write(
        &source,
        r#"export "C" def echo_opts(xs: List[Option[Result[Int, Bool]]]) -> List[Option[Result[Int, Bool]]]:
    return xs

export "C" def make_opts() -> List[Option[Result[Bool, Int]]]:
    rows: List[Option[Result[Bool, Int]]] = [Some(Ok(True)), Some(Err(3)), None]
    return rows

export "C" def echo_res(xs: List[Result[Option[Int], Option[Bool]]]) -> List[Result[Option[Int], Option[Bool]]]:
    return xs

export "C" def make_res() -> List[Result[Option[Bool], Option[Int]]]:
    rows: List[Result[Option[Bool], Option[Int]]] = [Ok(Some(True)), Err(None), Ok(None)]
    return rows

export "C" def echo_nested(xs: List[List[Option[Result[Int, Bool]]]]) -> List[List[Option[Result[Int, Bool]]]]:
    return xs

export "C" def opt_wrap(x: Option[List[Option[Result[Int, Bool]]]]) -> Option[List[Option[Result[Int, Bool]]]]:
    return x
"#,
    )
    .expect("write scalar enum builtin payload list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libbuiltinoptlistown.a");
    let llvm_archive = temp.path().join("libbuiltinoptlistllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CMono { tag: i64, a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionList { tag: i64, list: CList }
unsafe extern "C" {
    fn echo_opts(xs: CList) -> CList;
    fn make_opts() -> CList;
    fn echo_res(xs: CList) -> CList;
    fn make_res() -> CList;
    fn echo_nested(xs: CList) -> CList;
    fn opt_wrap(x: COptionList) -> COptionList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_mono_rows(rows: &[[i64; 3]]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * 24) as *mut CMono).write(CMono {
                tag: row[0],
                a: row[1],
                b: row[2],
            })
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn take_mono_rows(list: CList) -> Vec<[i64; 3]> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CMono, list.len as usize) }
            .iter()
            .map(|row| [row.tag, row.a, row.b])
            .collect()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn show(rows: &[[i64; 3]]) -> String {
    rows.iter()
        .map(|row| format!("{}:[{},{}]", row[0], row[1], row[2]))
        .collect::<Vec<_>>()
        .join(";")
}
fn alloc_nested_mono(groups: &[&[[i64; 3]]]) -> CList {
    let ptr = unsafe { octo_alloc((groups.len() * 16) as i64) };
    for (index, group) in groups.iter().enumerate() {
        let inner = alloc_mono_rows(group);
        unsafe { (ptr.add(index * 16) as *mut CList).write(inner) };
    }
    CList { ptr, len: groups.len() as i64 }
}
fn take_nested(list: CList) -> String {
    let groups = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CList, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    groups
        .iter()
        .map(|group| format!("{}:{}", group.len, show(&take_mono_rows(*group))))
        .collect::<Vec<_>>()
        .join("|")
}
fn main() {
    unsafe {
        println!(
            "opts={}",
            show(&take_mono_rows(echo_opts(alloc_mono_rows(&[
                [0, 0, 5],
                [0, 1, 2],
                [4, 0, 9],
                [0, 7, 3],
                [0, 0, 0],
                [7, 7, 7]
            ]))))
        );
        println!("opts_make={}", show(&take_mono_rows(make_opts())));
        println!(
            "res={}",
            show(&take_mono_rows(echo_res(alloc_mono_rows(&[
                [0, 0, 4],
                [0, 1, 9],
                [1, 0, 5],
                [1, 3, 0],
                [5, 0, 7],
                [0, 0, 0]
            ]))))
        );
        println!("res_make={}", show(&take_mono_rows(make_res())));
        println!(
            "nested={}",
            take_nested(echo_nested(alloc_nested_mono(&[
                &[[0, 0, 5], [0, 1, 2]],
                &[[7, 0, 2]]
            ])))
        );
        let wrapped = opt_wrap(COptionList {
            tag: 0,
            list: alloc_mono_rows(&[[0, 0, 0], [9, 1, 2]]),
        });
        println!(
            "opt_some={}:{}:{}",
            wrapped.tag,
            wrapped.list.len,
            show(&take_mono_rows(wrapped.list))
        );
        let wrapped_none = opt_wrap(COptionList {
            tag: 5,
            list: CList { ptr: std::ptr::null_mut(), len: 0 },
        });
        println!(
            "opt_none={}:{}:{}",
            wrapped_none.tag,
            wrapped_none.list.len,
            show(&take_mono_rows(wrapped_none.list))
        );
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar enum builtin payload list host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=builtinoptlistown", "host-owned");
    let llvm_host = compile_host("static=builtinoptlistllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "opts=0:[0,5];0:[1,1];1:[0,0];0:[1,1];0:[0,0];1:[0,0]\nopts_make=0:[0,1];0:[1,3];1:[0,0]\nres=0:[0,4];0:[1,0];1:[0,1];1:[1,0];1:[0,1];0:[0,0]\nres_make=0:[0,1];1:[1,0];0:[1,0]\nnested=2:0:[0,5];0:[1,1]|1:1:[0,0]\nopt_some=0:2:0:[0,0];1:[0,0]\nopt_none=1:0:\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_enum_builtin_payload_lists_match_llvm() {
    let temp = TempDir::new("extern-scalar-enum-builtin-payload-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMono { pub tag: i64, pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn read_rows(list: CList) -> Vec<CMono> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CMono, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn write_rows(rows: &[CMono]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * 24) as *mut CMono).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn mono(tag: i64, a: i64, b: i64) -> CMono {
    CMono { tag, a, b }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opts_next(xs: CList) -> CList {
    let out: Vec<CMono> = read_rows(xs)
        .into_iter()
        .map(|row| {
            if row.tag != 0 {
                mono(1, 0, 0)
            } else if row.a == 0 {
                mono(0, 0, row.b + 1)
            } else {
                mono(0, 1, if row.b > 0 { 0 } else { 1 })
            }
        })
        .collect();
    write_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opts_make() -> CList {
    write_rows(&[mono(0, 0, 7), mono(0, 1, 0), mono(1, 0, 0)])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_next(xs: CList) -> CList {
    let out: Vec<CMono> = read_rows(xs)
        .into_iter()
        .map(|row| {
            if row.tag == 0 {
                if row.a == 0 {
                    mono(0, 0, row.b + 1)
                } else {
                    mono(0, 1, 0)
                }
            } else if row.a == 0 {
                mono(1, 0, if row.b > 0 { 0 } else { 1 })
            } else {
                mono(1, 1, 0)
            }
        })
        .collect();
    write_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_make() -> CList {
    write_rows(&[
        mono(0, 0, 9),
        mono(1, 0, 1),
        mono(1, 1, 0),
        mono(0, 1, 0),
    ])
}
"#,
    )
    .expect("write scalar enum builtin payload list bridge");
    let bridge = temp
        .path()
        .join("libocto_scalar_enum_builtin_payload_list_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp
        .path()
        .join("extern_scalar_enum_builtin_payload_lists.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opts_next(xs: List[Option[Result[Int, Bool]]]) -> List[Option[Result[Int, Bool]]]
    def rs_opts_make() -> List[Option[Result[Int, Bool]]]
    def rs_res_next(xs: List[Result[Option[Int], Option[Bool]]]) -> List[Result[Option[Int], Option[Bool]]]
    def rs_res_make() -> List[Result[Option[Int], Option[Bool]]]

def opt_value(o: Option[Result[Int, Bool]]) -> Int:
    match o:
        case Some(r):
            match r:
                case Ok(v):
                    return v
                case Err(b):
                    if b:
                        return 1
                    return 0
        case None:
            return 99

def res_value(r: Result[Option[Int], Option[Bool]]) -> Int:
    match r:
        case Ok(v):
            match v:
                case Some(n):
                    return n
                case None:
                    return 0
        case Err(v):
            match v:
                case Some(b):
                    if b:
                        return 1
                    return 0
                case None:
                    return -1

def main():
    in1: List[Option[Result[Int, Bool]]] = [Some(Ok(3)), Some(Err(True)), None]
    a: List[Option[Result[Int, Bool]]] = rs_opts_next(in1)
    print(len(a))
    for i in 0..len(a):
        print(opt_value(a[i]))
    b: List[Option[Result[Int, Bool]]] = rs_opts_make()
    for i in 0..len(b):
        print(opt_value(b[i]))
    in2: List[Result[Option[Int], Option[Bool]]] = [Ok(Some(5)), Err(Some(False)), Err(None)]
    c: List[Result[Option[Int], Option[Bool]]] = rs_res_next(in2)
    print(len(c))
    for i in 0..len(c):
        print(res_value(c[i]))
    d: List[Result[Option[Int], Option[Bool]]] = rs_res_make()
    for i in 0..len(d):
        print(res_value(d[i]))
"#,
    )
    .expect("write extern scalar enum builtin payload list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "3\n4\n0\n99\n7\n0\n99\n3\n6\n1\n-1\n9\n1\n-1\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_struct_option_lists() {
    let temp = TempDir::new("library-scalar-struct-option-lists");
    let source = temp.path().join("owned_scalar_struct_option_lists.octo");
    fs::write(
        &source,
        r#"struct Point:
    x: Int
    y: Bool

struct Flag:
    on: Bool

export "C" def echo_opts(xs: List[Option[Point]]) -> List[Option[Point]]:
    return xs

export "C" def make_opts() -> List[Option[Flag]]:
    rows: List[Option[Flag]] = [Some(Flag(True)), None]
    return rows

export "C" def echo_res(xs: List[Result[Point, Flag]]) -> List[Result[Point, Flag]]:
    return xs

export "C" def make_res() -> List[Result[Flag, Point]]:
    rows: List[Result[Flag, Point]] = [Ok(Flag(True)), Err(Point(5, True))]
    return rows

export "C" def echo_nested(xs: List[List[Option[Point]]]) -> List[List[Option[Point]]]:
    return xs

export "C" def opt_wrap(x: Option[List[Option[Point]]]) -> Option[List[Option[Point]]]:
    return x
"#,
    )
    .expect("write scalar struct option/result list library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libstructoptlistown.a");
    let llvm_archive = temp.path().join("libstructoptlistllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CStruct2 { a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CMono { tag: i64, payload: CStruct2 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptionList { tag: i64, list: CList }
unsafe extern "C" {
    fn echo_opts(xs: CList) -> CList;
    fn make_opts() -> CList;
    fn echo_res(xs: CList) -> CList;
    fn make_res() -> CList;
    fn echo_nested(xs: CList) -> CList;
    fn opt_wrap(x: COptionList) -> COptionList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_mono_rows(rows: &[[i64; 3]]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * 24) as *mut CMono).write(CMono {
                tag: row[0],
                payload: CStruct2 { a: row[1], b: row[2] },
            })
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn take_mono_rows(list: CList) -> Vec<[i64; 3]> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CMono, list.len as usize) }
            .iter()
            .map(|row| [row.tag, row.payload.a, row.payload.b])
            .collect()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn show(rows: &[[i64; 3]]) -> String {
    rows.iter()
        .map(|row| format!("{}:[{},{}]", row[0], row[1], row[2]))
        .collect::<Vec<_>>()
        .join(";")
}
fn alloc_nested_mono(groups: &[&[[i64; 3]]]) -> CList {
    let ptr = unsafe { octo_alloc((groups.len() * 16) as i64) };
    for (index, group) in groups.iter().enumerate() {
        let inner = alloc_mono_rows(group);
        unsafe { (ptr.add(index * 16) as *mut CList).write(inner) };
    }
    CList { ptr, len: groups.len() as i64 }
}
fn take_nested(list: CList) -> String {
    let groups = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CList, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    groups
        .iter()
        .map(|group| format!("{}:{}", group.len, show(&take_mono_rows(*group))))
        .collect::<Vec<_>>()
        .join("|")
}
fn main() {
    unsafe {
        println!(
            "opts={}",
            show(&take_mono_rows(echo_opts(alloc_mono_rows(&[
                [0, 4, 5],
                [9, 7, 3],
                [0, -2, 0]
            ]))))
        );
        println!("opts_make={}", show(&take_mono_rows(make_opts())));
        println!(
            "res={}",
            show(&take_mono_rows(echo_res(alloc_mono_rows(&[
                [0, 5, 9],
                [4, 7, 99]
            ]))))
        );
        println!("res_make={}", show(&take_mono_rows(make_res())));
        println!(
            "nested={}",
            take_nested(echo_nested(alloc_nested_mono(&[
                &[[0, 1, 5], [7, 0, 0]],
                &[[0, 3, 0]]
            ])))
        );
        let wrapped = opt_wrap(COptionList {
            tag: 0,
            list: alloc_mono_rows(&[[0, 8, 3], [7, 2, 2]]),
        });
        println!(
            "opt_some={}:{}:{}",
            wrapped.tag,
            wrapped.list.len,
            show(&take_mono_rows(wrapped.list))
        );
        let wrapped_none = opt_wrap(COptionList {
            tag: 5,
            list: CList { ptr: std::ptr::null_mut(), len: 0 },
        });
        println!(
            "opt_none={}:{}:{}",
            wrapped_none.tag,
            wrapped_none.list.len,
            show(&take_mono_rows(wrapped_none.list))
        );
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar struct option/result list host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=structoptlistown", "host-owned");
    let llvm_host = compile_host("static=structoptlistllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "opts=0:[4,1];1:[0,0];0:[-2,0]\nopts_make=0:[1,0];1:[0,0]\nres=0:[5,1];1:[1,0]\nres_make=0:[1,0];1:[5,1]\nnested=2:0:[1,1];1:[0,0]|1:0:[3,0]\nopt_some=0:2:0:[8,1];1:[0,0]\nopt_none=1:0:\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_struct_option_lists_match_llvm() {
    let temp = TempDir::new("extern-scalar-struct-option-lists");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStruct2 { pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CMono { pub tag: i64, pub payload: CStruct2 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn read_rows(list: CList) -> Vec<CMono> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const CMono, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn write_rows(rows: &[CMono]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * 24) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * 24) as *mut CMono).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opts_next(xs: CList) -> CList {
    let out: Vec<CMono> = read_rows(xs)
        .into_iter()
        .map(|row| {
            if row.tag != 0 {
                CMono { tag: 1, payload: CStruct2 { a: 0, b: 0 } }
            } else {
                CMono {
                    tag: 0,
                    payload: CStruct2 {
                        a: row.payload.a + 1,
                        b: if row.payload.b != 0 { 5 } else { 0 },
                    },
                }
            }
        })
        .collect();
    write_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opts_make() -> CList {
    write_rows(&[
        CMono { tag: 0, payload: CStruct2 { a: 5, b: -3 } },
        CMono { tag: 9, payload: CStruct2 { a: 4, b: 8 } },
    ])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_next(xs: CList) -> CList {
    let out: Vec<CMono> = read_rows(xs)
        .into_iter()
        .map(|row| {
            if row.tag == 0 {
                CMono {
                    tag: 1,
                    payload: CStruct2 {
                        a: if row.payload.b != 0 { 7 } else { 0 },
                        b: 99,
                    },
                }
            } else {
                CMono {
                    tag: 0,
                    payload: CStruct2 { a: row.payload.a + 10, b: 3 },
                }
            }
        })
        .collect();
    write_rows(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_make() -> CList {
    write_rows(&[
        CMono { tag: 0, payload: CStruct2 { a: 4, b: 4 } },
        CMono { tag: 11, payload: CStruct2 { a: 6, b: 0 } },
    ])
}
"#,
    )
    .expect("write scalar struct option/result list bridge");
    let bridge = temp
        .path()
        .join("libocto_scalar_struct_option_list_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_struct_option_lists.octo");
    fs::write(
        &source,
        r#"struct Point:
    x: Int
    y: Bool

struct Flag:
    on: Bool

extern "C":
    def rs_opts_next(xs: List[Option[Point]]) -> List[Option[Point]]
    def rs_opts_make() -> List[Option[Point]]
    def rs_res_next(xs: List[Result[Point, Flag]]) -> List[Result[Point, Flag]]
    def rs_res_make() -> List[Result[Point, Flag]]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def main():
    xs: List[Option[Point]] = [Some(Point(4, True)), None]
    ys: List[Option[Point]] = rs_opts_next(xs)
    for i in 0..len(ys):
        match ys[i]:
            case Some(p):
                print(p.x)
                print(bit(p.y))
            case None:
                print(-1)
    ms: List[Option[Point]] = rs_opts_make()
    for i in 0..len(ms):
        match ms[i]:
            case Some(p):
                print(p.x)
                print(bit(p.y))
            case None:
                print(-1)
    rs: List[Result[Point, Flag]] = [Ok(Point(2, True)), Err(Flag(True))]
    r2: List[Result[Point, Flag]] = rs_res_next(rs)
    for i in 0..len(r2):
        match r2[i]:
            case Ok(p):
                print(p.x)
                print(bit(p.y))
            case Err(f):
                print(bit(f.on))
    rm: List[Result[Point, Flag]] = rs_res_make()
    for i in 0..len(rm):
        match rm[i]:
            case Ok(p):
                print(p.x)
                print(bit(p.y))
            case Err(f):
                print(bit(f.on))
"#,
    )
    .expect("write extern scalar struct option/result list fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "5\n1\n-1\n5\n1\n-1\n1\n11\n1\n4\n1\n1\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_triple_nested_scalar_options() {
    let temp = TempDir::new("library-triple-nested-scalar-options");
    let source = temp.path().join("owned_triple_options.octo");
    fs::write(
        &source,
        r#"export "C" def opt3_echo(x: Option[Option[Option[Int]]]) -> Option[Option[Option[Int]]]:
    return x

export "C" def opt3_flag(x: Option[Option[Option[Bool]]]) -> Option[Option[Option[Bool]]]:
    return x

export "C" def opt3_make(kind: Int, v: Int) -> Option[Option[Option[Int]]]:
    if kind == 3:
        return Some(Some(Some(v)))
    if kind == 2:
        return Some(Some(None))
    if kind == 1:
        return Some(None)
    return None

export "C" def opt3_rows_echo(xs: List[Option[Option[Option[Int]]]]) -> List[Option[Option[Option[Int]]]]:
    return xs

export "C" def opt3_rows_make() -> List[Option[Option[Option[Int]]]]:
    rows: List[Option[Option[Option[Int]]]] = [Some(Some(Some(9))), Some(Some(None)), None]
    return rows
"#,
    )
    .expect("write triple option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libopt3own.a");
    let llvm_archive = temp.path().join("libopt3llvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct COption { tag: i64, payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COption2 { tag: i64, inner: COption }
#[repr(C)]
#[derive(Clone, Copy)]
struct COption3 { tag: i64, inner: COption2 }
#[repr(C)]
struct CList3 { ptr: *mut COption3, len: i64 }
unsafe extern "C" {
    fn opt3_echo(x: COption3) -> COption3;
    fn opt3_flag(x: COption3) -> COption3;
    fn opt3_make(kind: i64, v: i64) -> COption3;
    fn opt3_rows_echo(xs: CList3) -> CList3;
    fn opt3_rows_make() -> CList3;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn wrap(tag: i64, inner: i64, tag2: i64, payload: i64) -> COption3 {
    COption3 { tag, inner: COption2 { tag: inner, inner: COption { tag: tag2, payload } } }
}
fn show(o: COption3) -> String {
    format!("[{},{},{},{}]", o.tag, o.inner.tag, o.inner.inner.tag, o.inner.inner.payload)
}
fn take(list: CList3) -> String {
    let values: Vec<COption3> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    values.iter().map(|row| show(*row)).collect::<Vec<_>>().join(";")
}
fn alloc_rows(rows: &[[i64; 4]]) -> CList3 {
    let ptr = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut COption3;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(wrap(row[0], row[1], row[2], row[3])) };
    }
    CList3 { ptr, len: rows.len() as i64 }
}
fn main() {
    unsafe {
        for value in [
            wrap(0, 0, 0, 5),
            wrap(0, 0, 1, 7),
            wrap(0, 1, 0, 9),
            wrap(3, 9, 11, 13),
            wrap(0, 0, 2, 13),
        ] {
            let echoed = opt3_echo(value);
            let flag = opt3_flag(value);
            println!("{} -> {} / {}", show(value), show(echoed), show(flag));
        }
        for kind in 0..4 {
            println!("m{} {}", kind, show(opt3_make(kind, 42)));
        }
        let rows = take(opt3_rows_echo(alloc_rows(&[
            [0, 0, 0, 1],
            [0, 0, 5, 2],
            [7, 9, 11, 13],
        ])));
        println!("rows={rows}");
        let made = take(opt3_rows_make());
        println!("made={made}");
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write triple option host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=opt3own", "host-owned");
    let llvm_host = compile_host("static=opt3llvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "[0,0,0,5] -> [0,0,0,5] / [0,0,0,1]\n[0,0,1,7] -> [0,0,1,0] / [0,0,1,0]\n[0,1,0,9] -> [0,1,0,0] / [0,1,0,0]\n[3,9,11,13] -> [1,0,0,0] / [1,0,0,0]\n[0,0,2,13] -> [0,0,1,0] / [0,0,1,0]\nm0 [1,0,0,0]\nm1 [0,1,0,0]\nm2 [0,0,1,0]\nm3 [0,0,0,42]\nrows=[0,0,0,1];[0,0,1,0];[1,0,0,0]\nmade=[0,0,0,9];[0,0,1,0];[1,0,0,0]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_triple_nested_scalar_options_match_llvm() {
    let temp = TempDir::new("extern-triple-nested-scalar-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption { pub tag: i64, pub payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption2 { pub tag: i64, pub inner: COption }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption3 { pub tag: i64, pub inner: COption2 }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt3_echo(x: COption3) -> COption3 {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt3_flag(x: COption3) -> COption3 {
    COption3 {
        tag: x.tag,
        inner: COption2 {
            tag: x.inner.tag,
            inner: COption {
                tag: x.inner.inner.tag,
                payload: if x.inner.inner.payload & 1 != 0 { 1 } else { 0 },
            },
        },
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt3_raw(v: i64) -> COption3 {
    COption3 { tag: 0, inner: COption2 { tag: 0, inner: COption { tag: 0, payload: v } } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt3_make(kind: i64, v: i64) -> COption3 {
    match kind {
        3 => COption3 { tag: 0, inner: COption2 { tag: 0, inner: COption { tag: 0, payload: v } } },
        2 => COption3 { tag: 0, inner: COption2 { tag: 0, inner: COption { tag: 1, payload: 0 } } },
        1 => COption3 { tag: 0, inner: COption2 { tag: 1, inner: COption { tag: 0, payload: 0 } } },
        _ => COption3 { tag: 1, inner: COption2 { tag: 0, inner: COption { tag: 0, payload: 0 } } },
    }
}
"#,
    )
    .expect("write triple option bridge");
    let bridge = temp.path().join("libocto_triple_option_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_triple_options.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt3_echo(x: Option[Option[Option[Int]]]) -> Option[Option[Option[Int]]]
    def rs_opt3_flag(x: Option[Option[Option[Bool]]]) -> Option[Option[Option[Bool]]]
    def rs_opt3_raw(v: Int) -> Option[Option[Option[Bool]]]
    def rs_opt3_make(kind: Int, v: Int) -> Option[Option[Option[Int]]]

def show3(v: Option[Option[Option[Int]]]):
    match v:
        case Some(a):
            match a:
                case Some(b):
                    match b:
                        case Some(x):
                            print(100 + x)
                        case None:
                            print(3)
                case None:
                    print(2)
        case None:
            print(1)

def showb3(v: Option[Option[Option[Bool]]]):
    match v:
        case Some(a):
            match a:
                case Some(b):
                    match b:
                        case Some(x):
                            if x:
                                print(13)
                            else:
                                print(10)
                        case None:
                            print(3)
                case None:
                    print(2)
        case None:
            print(1)

def main():
    k: Int = 0
    while k < 4:
        v = rs_opt3_make(k, 42)
        show3(v)
        show3(rs_opt3_echo(v))
        k += 1
    showb3(rs_opt3_flag(Some(Some(Some(True)))))
    showb3(rs_opt3_flag(Some(Some(Some(False)))))
    showb3(rs_opt3_flag(Some(Some(None))))
    showb3(rs_opt3_flag(None))
    showb3(rs_opt3_raw(2))
    showb3(rs_opt3_raw(4))
"#,
    )
    .expect("write extern triple option fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "1\n1\n2\n2\n3\n3\n142\n142\n13\n10\n3\n1\n13\n13\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_depth_four_nested_scalar_options() {
    let temp = TempDir::new("library-depth-four-nested-scalar-options");
    let source = temp.path().join("owned_opt4.octo");
    fs::write(
        &source,
        r#"export "C" def opt4_echo(x: Option[Option[Option[Option[Int]]]]) -> Option[Option[Option[Option[Int]]]]:
    return x

export "C" def opt4_flag(x: Option[Option[Option[Option[Bool]]]]) -> Option[Option[Option[Option[Bool]]]]:
    return x

export "C" def opt4_make(kind: Int, v: Int) -> Option[Option[Option[Option[Int]]]]:
    if kind == 4:
        return Some(Some(Some(Some(v))))
    if kind == 3:
        return Some(Some(Some(None)))
    if kind == 2:
        return Some(Some(None))
    if kind == 1:
        return Some(None)
    return None

export "C" def opt4_rows_echo(xs: List[Option[Option[Option[Option[Int]]]]]) -> List[Option[Option[Option[Option[Int]]]]]:
    return xs

export "C" def opt4_rows_make() -> List[Option[Option[Option[Option[Int]]]]]:
    rows: List[Option[Option[Option[Option[Int]]]]] = [Some(Some(Some(Some(9)))), Some(Some(Some(None))), None]
    return rows
"#,
    )
    .expect("write depth four option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libopt4own.a");
    let llvm_archive = temp.path().join("libopt4llvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct COption { tag: i64, payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COption2 { tag: i64, inner: COption }
#[repr(C)]
#[derive(Clone, Copy)]
struct COption3 { tag: i64, inner: COption2 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COption4 { tag: i64, inner: COption3 }
#[repr(C)]
struct CList4 { ptr: *mut COption4, len: i64 }
unsafe extern "C" {
    fn opt4_echo(x: COption4) -> COption4;
    fn opt4_flag(x: COption4) -> COption4;
    fn opt4_make(kind: i64, v: i64) -> COption4;
    fn opt4_rows_echo(xs: CList4) -> CList4;
    fn opt4_rows_make() -> CList4;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn wrap(tag: i64, tag1: i64, tag2: i64, tag3: i64, payload: i64) -> COption4 {
    COption4 {
        tag,
        inner: COption3 {
            tag: tag1,
            inner: COption2 {
                tag: tag2,
                inner: COption { tag: tag3, payload },
            },
        },
    }
}
fn show(o: COption4) -> String {
    format!(
        "[{},{},{},{},{}]",
        o.tag, o.inner.tag, o.inner.inner.tag, o.inner.inner.inner.tag, o.inner.inner.inner.payload
    )
}
fn take(list: CList4) -> String {
    let values: Vec<COption4> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    values.iter().map(|row| show(*row)).collect::<Vec<_>>().join(";")
}
fn alloc_rows(rows: &[[i64; 5]]) -> CList4 {
    let ptr = unsafe { octo_alloc((rows.len() * 40) as i64) } as *mut COption4;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(wrap(row[0], row[1], row[2], row[3], row[4])) };
    }
    CList4 { ptr, len: rows.len() as i64 }
}
fn main() {
    unsafe {
        for value in [
            wrap(0, 0, 0, 0, 5),
            wrap(0, 0, 0, 1, 7),
            wrap(0, 0, 1, 0, 9),
            wrap(0, 1, 0, 0, 11),
            wrap(3, 9, 11, 13, 15),
            wrap(0, 0, 0, 2, 13),
        ] {
            let echoed = opt4_echo(value);
            let flag = opt4_flag(value);
            println!("{} -> {} / {}", show(value), show(echoed), show(flag));
        }
        for kind in 0..5 {
            println!("m{} {}", kind, show(opt4_make(kind, 42)));
        }
        let rows = take(opt4_rows_echo(alloc_rows(&[
            [0, 0, 0, 0, 1],
            [0, 0, 0, 5, 2],
            [7, 9, 11, 13, 15],
        ])));
        println!("rows={rows}");
        let made = take(opt4_rows_make());
        println!("made={made}");
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write depth four option host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=opt4own", "host-owned");
    let llvm_host = compile_host("static=opt4llvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "[0,0,0,0,5] -> [0,0,0,0,5] / [0,0,0,0,1]\n[0,0,0,1,7] -> [0,0,0,1,0] / [0,0,0,1,0]\n[0,0,1,0,9] -> [0,0,1,0,0] / [0,0,1,0,0]\n[0,1,0,0,11] -> [0,1,0,0,0] / [0,1,0,0,0]\n[3,9,11,13,15] -> [1,0,0,0,0] / [1,0,0,0,0]\n[0,0,0,2,13] -> [0,0,0,1,0] / [0,0,0,1,0]\nm0 [1,0,0,0,0]\nm1 [0,1,0,0,0]\nm2 [0,0,1,0,0]\nm3 [0,0,0,1,0]\nm4 [0,0,0,0,42]\nrows=[0,0,0,0,1];[0,0,0,1,0];[1,0,0,0,0]\nmade=[0,0,0,0,9];[0,0,0,1,0];[1,0,0,0,0]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_depth_four_nested_scalar_options_match_llvm() {
    let temp = TempDir::new("extern-depth-four-nested-scalar-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption { pub tag: i64, pub payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption2 { pub tag: i64, pub inner: COption }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption3 { pub tag: i64, pub inner: COption2 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption4 { pub tag: i64, pub inner: COption3 }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt4_echo(x: COption4) -> COption4 {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt4_flag(x: COption4) -> COption4 {
    COption4 {
        tag: x.tag,
        inner: COption3 {
            tag: x.inner.tag,
            inner: COption2 {
                tag: x.inner.inner.tag,
                inner: COption {
                    tag: x.inner.inner.inner.tag,
                    payload: if x.inner.inner.inner.payload & 1 != 0 { 1 } else { 0 },
                },
            },
        },
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt4_raw(v: i64) -> COption4 {
    COption4 {
        tag: 0,
        inner: COption3 {
            tag: 0,
            inner: COption2 {
                tag: 0,
                inner: COption { tag: 0, payload: v },
            },
        },
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt4_make(kind: i64, v: i64) -> COption4 {
    match kind {
        4 => COption4 { tag: 0, inner: COption3 { tag: 0, inner: COption2 { tag: 0, inner: COption { tag: 0, payload: v } } } },
        3 => COption4 { tag: 0, inner: COption3 { tag: 0, inner: COption2 { tag: 0, inner: COption { tag: 1, payload: 0 } } } },
        2 => COption4 { tag: 0, inner: COption3 { tag: 0, inner: COption2 { tag: 1, inner: COption { tag: 0, payload: 0 } } } },
        1 => COption4 { tag: 0, inner: COption3 { tag: 1, inner: COption2 { tag: 0, inner: COption { tag: 0, payload: 0 } } } },
        _ => COption4 { tag: 1, inner: COption3 { tag: 0, inner: COption2 { tag: 0, inner: COption { tag: 0, payload: 0 } } } },
    }
}
"#,
    )
    .expect("write depth four option bridge");
    let bridge = temp.path().join("libocto_opt4_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_opt4.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt4_echo(x: Option[Option[Option[Option[Int]]]]) -> Option[Option[Option[Option[Int]]]]
    def rs_opt4_flag(x: Option[Option[Option[Option[Bool]]]]) -> Option[Option[Option[Option[Bool]]]]
    def rs_opt4_raw(v: Int) -> Option[Option[Option[Option[Bool]]]]
    def rs_opt4_make(kind: Int, v: Int) -> Option[Option[Option[Option[Int]]]]

def show4(v: Option[Option[Option[Option[Int]]]]):
    match v:
        case Some(a):
            match a:
                case Some(b):
                    match b:
                        case Some(c):
                            match c:
                                case Some(x):
                                    print(100 + x)
                                case None:
                                    print(3)
                        case None:
                            print(2)
                case None:
                    print(1)
        case None:
            print(0)

def showb4(v: Option[Option[Option[Option[Bool]]]]):
    match v:
        case Some(a):
            match a:
                case Some(b):
                    match b:
                        case Some(c):
                            match c:
                                case Some(x):
                                    if x:
                                        print(14)
                                    else:
                                        print(10)
                                case None:
                                    print(3)
                        case None:
                            print(2)
                case None:
                    print(1)
        case None:
            print(0)

def main():
    k: Int = 0
    while k < 5:
        v = rs_opt4_make(k, 42)
        show4(v)
        show4(rs_opt4_echo(v))
        k += 1
    showb4(rs_opt4_flag(Some(Some(Some(Some(True))))))
    showb4(rs_opt4_flag(Some(Some(Some(Some(False))))))
    showb4(rs_opt4_flag(Some(Some(Some(None)))))
    showb4(rs_opt4_flag(None))
    showb4(rs_opt4_raw(2))
    showb4(rs_opt4_raw(4))
"#,
    )
    .expect("write extern depth four option fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "0\n0\n1\n1\n2\n2\n3\n3\n142\n142\n14\n10\n3\n0\n14\n14\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_depth_five_nested_scalar_options() {
    let temp = TempDir::new("library-depth-five-nested-scalar-options");
    let source = temp.path().join("owned_opt5.octo");
    fs::write(
        &source,
        r#"export "C" def opt5_echo(x: Option[Option[Option[Option[Option[Int]]]]]) -> Option[Option[Option[Option[Option[Int]]]]]:
    return x

export "C" def opt5_flag(x: Option[Option[Option[Option[Option[Bool]]]]]) -> Option[Option[Option[Option[Option[Bool]]]]]:
    return x

export "C" def opt5_make(kind: Int, v: Int) -> Option[Option[Option[Option[Option[Int]]]]]:
    if kind == 5:
        return Some(Some(Some(Some(Some(v)))))
    if kind == 4:
        return Some(Some(Some(Some(None))))
    if kind == 3:
        return Some(Some(Some(None)))
    if kind == 2:
        return Some(Some(None))
    if kind == 1:
        return Some(None)
    return None

export "C" def opt5_rows_echo(xs: List[Option[Option[Option[Option[Option[Int]]]]]]) -> List[Option[Option[Option[Option[Option[Int]]]]]]:
    return xs

export "C" def opt5_rows_make() -> List[Option[Option[Option[Option[Option[Int]]]]]]:
    rows: List[Option[Option[Option[Option[Option[Int]]]]]] = [Some(Some(Some(Some(Some(9))))), Some(Some(Some(Some(None)))), None]
    return rows
"#,
    )
    .expect("write depth five option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libopt5own.a");
    let llvm_archive = temp.path().join("libopt5llvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct COption { tag: i64, payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COption2 { tag: i64, inner: COption }
#[repr(C)]
#[derive(Clone, Copy)]
struct COption3 { tag: i64, inner: COption2 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COption4 { tag: i64, inner: COption3 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COption5 { tag: i64, inner: COption4 }
#[repr(C)]
struct CList5 { ptr: *mut COption5, len: i64 }
unsafe extern "C" {
    fn opt5_echo(x: COption5) -> COption5;
    fn opt5_flag(x: COption5) -> COption5;
    fn opt5_make(kind: i64, v: i64) -> COption5;
    fn opt5_rows_echo(xs: CList5) -> CList5;
    fn opt5_rows_make() -> CList5;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn wrap(tag: i64, tag1: i64, tag2: i64, tag3: i64, tag4: i64, payload: i64) -> COption5 {
    COption5 {
        tag,
        inner: COption4 {
            tag: tag1,
            inner: COption3 {
                tag: tag2,
                inner: COption2 {
                    tag: tag3,
                    inner: COption { tag: tag4, payload },
                },
            },
        },
    }
}
fn show(o: COption5) -> String {
    format!(
        "[{},{},{},{},{},{}]",
        o.tag,
        o.inner.tag,
        o.inner.inner.tag,
        o.inner.inner.inner.tag,
        o.inner.inner.inner.inner.tag,
        o.inner.inner.inner.inner.payload
    )
}
fn take(list: CList5) -> String {
    let values: Vec<COption5> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    values.iter().map(|row| show(*row)).collect::<Vec<_>>().join(";")
}
fn alloc_rows(rows: &[[i64; 6]]) -> CList5 {
    let ptr = unsafe { octo_alloc((rows.len() * 48) as i64) } as *mut COption5;
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            ptr.add(index)
                .write(wrap(row[0], row[1], row[2], row[3], row[4], row[5]))
        };
    }
    CList5 { ptr, len: rows.len() as i64 }
}
fn main() {
    unsafe {
        for value in [
            wrap(0, 0, 0, 0, 0, 5),
            wrap(0, 0, 0, 0, 1, 7),
            wrap(0, 0, 0, 1, 0, 9),
            wrap(0, 0, 1, 0, 0, 11),
            wrap(3, 9, 11, 13, 15, 17),
            wrap(0, 0, 0, 0, 2, 13),
        ] {
            let echoed = opt5_echo(value);
            let flag = opt5_flag(value);
            println!("{} -> {} / {}", show(value), show(echoed), show(flag));
        }
        for kind in 0..6 {
            println!("m{} {}", kind, show(opt5_make(kind, 42)));
        }
        let rows = take(opt5_rows_echo(alloc_rows(&[
            [0, 0, 0, 0, 0, 1],
            [0, 0, 5, 2, 3, 4],
            [7, 9, 11, 13, 15, 17],
        ])));
        println!("rows={rows}");
        let made = take(opt5_rows_make());
        println!("made={made}");
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write depth five option host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=opt5own", "host-owned");
    let llvm_host = compile_host("static=opt5llvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "[0,0,0,0,0,5] -> [0,0,0,0,0,5] / [0,0,0,0,0,1]\n[0,0,0,0,1,7] -> [0,0,0,0,1,0] / [0,0,0,0,1,0]\n[0,0,0,1,0,9] -> [0,0,0,1,0,0] / [0,0,0,1,0,0]\n[0,0,1,0,0,11] -> [0,0,1,0,0,0] / [0,0,1,0,0,0]\n[3,9,11,13,15,17] -> [1,0,0,0,0,0] / [1,0,0,0,0,0]\n[0,0,0,0,2,13] -> [0,0,0,0,1,0] / [0,0,0,0,1,0]\nm0 [1,0,0,0,0,0]\nm1 [0,1,0,0,0,0]\nm2 [0,0,1,0,0,0]\nm3 [0,0,0,1,0,0]\nm4 [0,0,0,0,1,0]\nm5 [0,0,0,0,0,42]\nrows=[0,0,0,0,0,1];[0,0,1,0,0,0];[1,0,0,0,0,0]\nmade=[0,0,0,0,0,9];[0,0,0,0,1,0];[1,0,0,0,0,0]\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_depth_five_nested_scalar_options_match_llvm() {
    let temp = TempDir::new("extern-depth-five-nested-scalar-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption { pub tag: i64, pub payload: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption2 { pub tag: i64, pub inner: COption }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption3 { pub tag: i64, pub inner: COption2 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption4 { pub tag: i64, pub inner: COption3 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COption5 { pub tag: i64, pub inner: COption4 }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt5_echo(x: COption5) -> COption5 {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt5_flag(x: COption5) -> COption5 {
    COption5 {
        tag: x.tag,
        inner: COption4 {
            tag: x.inner.tag,
            inner: COption3 {
                tag: x.inner.inner.tag,
                inner: COption2 {
                    tag: x.inner.inner.inner.tag,
                    inner: COption {
                        tag: x.inner.inner.inner.inner.tag,
                        payload: if x.inner.inner.inner.inner.payload & 1 != 0 { 1 } else { 0 },
                    },
                },
            },
        },
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt5_raw(v: i64) -> COption5 {
    COption5 {
        tag: 0,
        inner: COption4 {
            tag: 0,
            inner: COption3 {
                tag: 0,
                inner: COption2 {
                    tag: 0,
                    inner: COption { tag: 0, payload: v },
                },
            },
        },
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt5_make(kind: i64, v: i64) -> COption5 {
    match kind {
        5 => COption5 { tag: 0, inner: COption4 { tag: 0, inner: COption3 { tag: 0, inner: COption2 { tag: 0, inner: COption { tag: 0, payload: v } } } } },
        4 => COption5 { tag: 0, inner: COption4 { tag: 0, inner: COption3 { tag: 0, inner: COption2 { tag: 0, inner: COption { tag: 1, payload: 0 } } } } },
        3 => COption5 { tag: 0, inner: COption4 { tag: 0, inner: COption3 { tag: 0, inner: COption2 { tag: 1, inner: COption { tag: 0, payload: 0 } } } } },
        2 => COption5 { tag: 0, inner: COption4 { tag: 0, inner: COption3 { tag: 1, inner: COption2 { tag: 0, inner: COption { tag: 0, payload: 0 } } } } },
        1 => COption5 { tag: 0, inner: COption4 { tag: 1, inner: COption3 { tag: 0, inner: COption2 { tag: 0, inner: COption { tag: 0, payload: 0 } } } } },
        _ => COption5 { tag: 1, inner: COption4 { tag: 0, inner: COption3 { tag: 0, inner: COption2 { tag: 0, inner: COption { tag: 0, payload: 0 } } } } },
    }
}
"#,
    )
    .expect("write depth five option bridge");
    let bridge = temp.path().join("libocto_opt5_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_opt5.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt5_echo(x: Option[Option[Option[Option[Option[Int]]]]]) -> Option[Option[Option[Option[Option[Int]]]]]
    def rs_opt5_flag(x: Option[Option[Option[Option[Option[Bool]]]]]) -> Option[Option[Option[Option[Option[Bool]]]]]
    def rs_opt5_raw(v: Int) -> Option[Option[Option[Option[Option[Bool]]]]]
    def rs_opt5_make(kind: Int, v: Int) -> Option[Option[Option[Option[Option[Int]]]]]

def show5(v: Option[Option[Option[Option[Option[Int]]]]]):
    match v:
        case Some(a):
            match a:
                case Some(b):
                    match b:
                        case Some(c):
                            match c:
                                case Some(d):
                                    match d:
                                        case Some(x):
                                            print(100 + x)
                                        case None:
                                            print(4)
                                case None:
                                    print(3)
                        case None:
                            print(2)
                case None:
                    print(1)
        case None:
            print(0)

def showb5(v: Option[Option[Option[Option[Option[Bool]]]]]):
    match v:
        case Some(a):
            match a:
                case Some(b):
                    match b:
                        case Some(c):
                            match c:
                                case Some(d):
                                    match d:
                                        case Some(x):
                                            if x:
                                                print(15)
                                            else:
                                                print(10)
                                        case None:
                                            print(4)
                                case None:
                                    print(3)
                        case None:
                            print(2)
                case None:
                    print(1)
        case None:
            print(0)

def main():
    k: Int = 0
    while k < 6:
        v = rs_opt5_make(k, 42)
        show5(v)
        show5(rs_opt5_echo(v))
        k += 1
    showb5(rs_opt5_flag(Some(Some(Some(Some(Some(True)))))))
    showb5(rs_opt5_flag(Some(Some(Some(Some(Some(False)))))))
    showb5(rs_opt5_flag(Some(Some(Some(Some(None))))))
    showb5(rs_opt5_flag(None))
    showb5(rs_opt5_raw(2))
    showb5(rs_opt5_raw(4))
"#,
    )
    .expect("write extern depth five option fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "0\n0\n1\n1\n2\n2\n3\n3\n4\n4\n142\n142\n15\n10\n4\n0\n15\n15\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_depth3_str_option_values_and_lists() {
    let temp = TempDir::new("library-depth3-str-option-values-lists");
    let source = temp.path().join("owned_depth3_str_option.octo");
    fs::write(
        &source,
        r#"export "C" def opt3str_echo(x: Option[Option[Option[Str]]]) -> Option[Option[Option[Str]]]:
    return x

export "C" def opt3str_make(which: Int) -> Option[Option[Option[Str]]]:
    if which == 0:
        return Some(Some(Some("in" + "!")))
    if which == 1:
        return Some(Some(None))
    if which == 2:
        return Some(None)
    return None

export "C" def opt3str_wrap(x: Option[Option[Option[Str]]]) -> Option[Option[Option[Str]]]:
    match x:
        case Some(mid):
            match mid:
                case Some(inner):
                    match inner:
                        case Some(s):
                            return Some(Some(Some("<" + s + ">")))
                        case None:
                            return Some(Some(None))
                case None:
                    return Some(None)
        case None:
            return None

export "C" def opt3str_len(x: Option[Option[Option[Str]]]) -> Int:
    match x:
        case Some(mid):
            match mid:
                case Some(inner):
                    match inner:
                        case Some(s):
                            return len(s)
                        case None:
                            return -3
                case None:
                    return -2
        case None:
            return -1

export "C" def opt3str_rows_echo(xs: List[Option[Option[Option[Str]]]]) -> List[Option[Option[Option[Str]]]]:
    return xs

export "C" def opt3str_rows_make() -> List[Option[Option[Option[Str]]]]:
    rows: List[Option[Option[Option[Str]]]] = [Some(Some(Some("a" + "b"))), Some(Some(None)), Some(None), None]
    return rows

export "C" def opt3str_rows_score(xs: List[Option[Option[Option[Str]]]]) -> Int:
    total = 0
    for i in 0..len(xs):
        r: Option[Option[Option[Str]]] = xs[i].clone()
        match r:
            case Some(mid):
                match mid:
                    case Some(inner):
                        match inner:
                            case Some(s):
                                total += len(s)
                            case None:
                                total += 100
                    case None:
                        total += 10
            case None:
                total += 1
    return total
"#,
    )
    .expect("write depth-3 str option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libopt3strown.a");
    let llvm_archive = temp.path().join("libopt3strllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct COptStr { tag: i64, ptr: i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptOptStr { tag: i64, inner: COptStr }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptOptOptStr { tag: i64, inner: COptOptStr }
#[repr(C)]
struct COptOptOptStrList { ptr: *mut COptOptOptStr, len: i64 }
unsafe extern "C" {
    fn opt3str_echo(x: COptOptOptStr) -> COptOptOptStr;
    fn opt3str_make(which: i64) -> COptOptOptStr;
    fn opt3str_wrap(x: COptOptOptStr) -> COptOptOptStr;
    fn opt3str_len(x: COptOptOptStr) -> i64;
    fn opt3str_rows_echo(xs: COptOptOptStrList) -> COptOptOptStrList;
    fn opt3str_rows_make() -> COptOptOptStrList;
    fn opt3str_rows_score(xs: COptOptOptStrList) -> i64;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> String {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    String::from_utf8(bytes).expect("utf-8")
}
fn some_some_some(bytes: &[u8]) -> COptOptOptStr {
    let (ptr, len) = own_bytes(bytes);
    COptOptOptStr {
        tag: 0,
        inner: COptOptStr { tag: 0, inner: COptStr { tag: 0, ptr, len } },
    }
}
fn some_some_none() -> COptOptOptStr {
    COptOptOptStr {
        tag: 0,
        inner: COptOptStr { tag: 0, inner: COptStr { tag: 1, ptr: 0, len: 0 } },
    }
}
fn some_mid_none() -> COptOptOptStr {
    COptOptOptStr {
        tag: 0,
        inner: COptOptStr { tag: 1, inner: COptStr { tag: 0, ptr: 0, len: 0 } },
    }
}
fn none_garbage() -> COptOptOptStr {
    COptOptOptStr {
        tag: 3,
        inner: COptOptStr { tag: 5, inner: COptStr { tag: 7, ptr: 99, len: 77 } },
    }
}
fn show(value: COptOptOptStr) -> String {
    if value.tag != 0 {
        return format!(
            "none:{},{},{},{}",
            value.inner.tag,
            value.inner.inner.tag,
            value.inner.inner.ptr,
            value.inner.inner.len
        );
    }
    if value.inner.tag != 0 {
        return format!(
            "mid_none:{},{},{},{}",
            value.inner.tag,
            value.inner.inner.tag,
            value.inner.inner.ptr,
            value.inner.inner.len
        );
    }
    if value.inner.inner.tag == 0 {
        format!(
            "some(some(some:{}))",
            take_bytes(value.inner.inner.ptr, value.inner.inner.len)
        )
    } else {
        format!(
            "some(some(none:{}:{},{}))",
            value.inner.inner.tag,
            value.inner.inner.ptr,
            value.inner.inner.len
        )
    }
}
fn alloc_rows(rows: &[COptOptOptStr]) -> COptOptOptStrList {
    let ptr = unsafe { octo_alloc((rows.len() * 40) as i64) } as *mut COptOptOptStr;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptOptOptStrList { ptr, len: rows.len() as i64 }
}
fn take_rows(list: COptOptOptStrList) -> String {
    let rows: Vec<COptOptOptStr> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    let rendered = rows.iter().map(|row| show(*row)).collect::<Vec<_>>().join(";");
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rendered
}
fn main() {
    unsafe {
        println!("echo_some={}", show(opt3str_echo(some_some_some(b"hi"))));
        println!("echo_inner_none={}", show(opt3str_echo(some_some_none())));
        println!("echo_mid_none={}", show(opt3str_echo(some_mid_none())));
        println!("echo_none={}", show(opt3str_echo(none_garbage())));
        for which in 0..4 {
            println!("m{}={}", which, show(opt3str_make(which)));
        }
        println!("wrap_some={}", show(opt3str_wrap(some_some_some(b"x"))));
        println!("wrap_inner_none={}", show(opt3str_wrap(some_some_none())));
        println!("wrap_mid_none={}", show(opt3str_wrap(some_mid_none())));
        println!("wrap_none={}", show(opt3str_wrap(none_garbage())));
        println!("len_some={}", opt3str_len(some_some_some(b"abc")));
        println!("len_inner_none={}", opt3str_len(some_some_none()));
        println!("len_mid_none={}", opt3str_len(some_mid_none()));
        println!("len_none={}", opt3str_len(none_garbage()));
        let rows_in = alloc_rows(&[
            some_some_some(b"ab"),
            some_some_none(),
            some_mid_none(),
            none_garbage(),
        ]);
        println!("rows_echo={}", take_rows(opt3str_rows_echo(rows_in)));
        println!("rows_make={}", take_rows(opt3str_rows_make()));
        let rows_score = alloc_rows(&[
            some_some_some(b"ab"),
            some_some_none(),
            some_mid_none(),
            none_garbage(),
        ]);
        println!("rows_score={}", opt3str_rows_score(rows_score));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write depth-3 str option host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=opt3strown", "host-owned");
    let llvm_host = compile_host("static=opt3strllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = concat!(
        "echo_some=some(some(some:hi))\n",
        "echo_inner_none=some(some(none:1:0,0))\n",
        "echo_mid_none=mid_none:1,0,0,0\n",
        "echo_none=none:0,0,0,0\n",
        "m0=some(some(some:in!))\n",
        "m1=some(some(none:1:0,0))\n",
        "m2=mid_none:1,0,0,0\n",
        "m3=none:0,0,0,0\n",
        "wrap_some=some(some(some:<x>))\n",
        "wrap_inner_none=some(some(none:1:0,0))\n",
        "wrap_mid_none=mid_none:1,0,0,0\n",
        "wrap_none=none:0,0,0,0\n",
        "len_some=3\n",
        "len_inner_none=-3\n",
        "len_mid_none=-2\n",
        "len_none=-1\n",
        "rows_echo=some(some(some:ab));some(some(none:1:0,0));mid_none:1,0,0,0;none:0,0,0,0\n",
        "rows_make=some(some(some:ab));some(some(none:1:0,0));mid_none:1,0,0,0;none:0,0,0,0\n",
        "rows_score=113\n",
    );
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_depth3_str_options_match_llvm() {
    let temp = TempDir::new("extern-depth3-str-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptStr { pub tag: i64, pub ptr: i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptOptStr { pub tag: i64, pub inner: COptStr }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptOptOptStr { pub tag: i64, pub inner: COptOptStr }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptOptOptStrList { pub ptr: *mut COptOptOptStr, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> Vec<u8> {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    bytes
}
fn some_some_some(bytes: &[u8]) -> COptOptOptStr {
    let (ptr, len) = own_bytes(bytes);
    COptOptOptStr {
        tag: 0,
        inner: COptOptStr { tag: 0, inner: COptStr { tag: 0, ptr, len } },
    }
}
fn some_some_none() -> COptOptOptStr {
    COptOptOptStr {
        tag: 0,
        inner: COptOptStr { tag: 0, inner: COptStr { tag: 1, ptr: 0, len: 0 } },
    }
}
fn some_mid_none() -> COptOptOptStr {
    COptOptOptStr {
        tag: 0,
        inner: COptOptStr { tag: 1, inner: COptStr { tag: 0, ptr: 0, len: 0 } },
    }
}
fn none_raw() -> COptOptOptStr {
    COptOptOptStr {
        tag: 7,
        inner: COptOptStr { tag: 9, inner: COptStr { tag: 11, ptr: 13, len: 17 } },
    }
}
fn make_rows(rows: &[COptOptOptStr]) -> COptOptOptStrList {
    let ptr = unsafe { octo_alloc((rows.len() * 40) as i64) } as *mut COptOptOptStr;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptOptOptStrList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt3str_make(which: i64) -> COptOptOptStr {
    if which == 0 {
        return some_some_some(b"made!");
    }
    if which == 1 {
        return some_some_none();
    }
    if which == 2 {
        return some_mid_none();
    }
    none_raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt3str_wrap(x: COptOptOptStr) -> COptOptOptStr {
    if x.tag != 0 {
        return none_raw();
    }
    if x.inner.tag != 0 {
        return some_mid_none();
    }
    if x.inner.inner.tag != 0 {
        return some_some_none();
    }
    let old = take_bytes(x.inner.inner.ptr, x.inner.inner.len);
    let mut out = Vec::with_capacity(old.len() + 2);
    out.push(b'[');
    out.extend_from_slice(&old);
    out.push(b']');
    some_some_some(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt3str_len(x: COptOptOptStr) -> i64 {
    if x.tag != 0 {
        return -1;
    }
    if x.inner.tag != 0 {
        return -2;
    }
    if x.inner.inner.tag != 0 {
        return -3;
    }
    take_bytes(x.inner.inner.ptr, x.inner.inner.len).len() as i64
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt3str_rows_make() -> COptOptOptStrList {
    let rows = [some_some_some(b"hi"), some_some_none(), some_mid_none(), none_raw()];
    make_rows(&rows)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt3str_rows_flip(xs: COptOptOptStrList) -> COptOptOptStrList {
    let mut out = Vec::with_capacity(xs.len as usize);
    for index in 0..xs.len as usize {
        let row = unsafe { *xs.ptr.add(index) };
        if row.tag != 0 {
            out.push(some_some_some(b"n"));
        } else if row.inner.tag != 0 {
            out.push(some_mid_none());
        } else if row.inner.inner.tag != 0 {
            out.push(some_some_none());
        } else {
            let old = take_bytes(row.inner.inner.ptr, row.inner.inner.len);
            let mut bytes = Vec::with_capacity(old.len() + 2);
            bytes.push(b'<');
            bytes.extend_from_slice(&old);
            bytes.push(b'>');
            out.push(some_some_some(&bytes));
        }
    }
    unsafe { octo_free(xs.ptr as *mut u8) };
    make_rows(&out)
}
"#,
    )
    .expect("write depth-3 str option bridge");
    let bridge = temp.path().join("libocto_opt3str_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_opt3str.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt3str_make(which: Int) -> Option[Option[Option[Str]]]
    def rs_opt3str_wrap(x: Option[Option[Option[Str]]]) -> Option[Option[Option[Str]]]
    def rs_opt3str_len(x: Option[Option[Option[Str]]]) -> Int
    def rs_opt3str_rows_make() -> List[Option[Option[Option[Str]]]]
    def rs_opt3str_rows_flip(xs: List[Option[Option[Option[Str]]]]) -> List[Option[Option[Option[Str]]]]

def show(x: Option[Option[Option[Str]]]):
    match x:
        case Some(mid):
            match mid:
                case Some(inner):
                    match inner:
                        case Some(s):
                            print("some:" + s)
                        case None:
                            print("inner:none")
                case None:
                    print("mid:none")
        case None:
            print("none")

def show_rows(rows: List[Option[Option[Option[Str]]]]):
    for i in 0..len(rows):
        r: Option[Option[Option[Str]]] = rows[i].clone()
        show(r)

def main():
    for k in 0..4:
        show(rs_opt3str_make(k))
        show(rs_opt3str_make(k))
    show(Some(Some(Some("a" + "b"))))
    show(Some(Some(None)))
    show(Some(None))
    show(None)
    show(rs_opt3str_wrap(Some(Some(Some("x")))))
    show(rs_opt3str_wrap(Some(Some(None))))
    show(rs_opt3str_wrap(Some(None)))
    show(rs_opt3str_wrap(None))
    print(rs_opt3str_len(Some(Some(Some("abcd")))))
    print(rs_opt3str_len(Some(Some(None))))
    print(rs_opt3str_len(Some(None)))
    print(rs_opt3str_len(None))
    made: List[Option[Option[Option[Str]]]] = rs_opt3str_rows_make()
    show_rows(made)
    rows: List[Option[Option[Option[Str]]]] = [Some(Some(Some("a" + "b"))), Some(Some(None)), Some(None), None]
    flipped: List[Option[Option[Option[Str]]]] = rs_opt3str_rows_flip(rows)
    show_rows(flipped)
"#,
    )
    .expect("write extern depth-3 str option fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = concat!(
        "some:made!\n",
        "some:made!\n",
        "inner:none\n",
        "inner:none\n",
        "mid:none\n",
        "mid:none\n",
        "none\n",
        "none\n",
        "some:ab\n",
        "inner:none\n",
        "mid:none\n",
        "none\n",
        "some:[x]\n",
        "inner:none\n",
        "mid:none\n",
        "none\n",
        "4\n",
        "-3\n",
        "-2\n",
        "-1\n",
        "some:hi\n",
        "inner:none\n",
        "mid:none\n",
        "none\n",
        "some:<ab>\n",
        "inner:none\n",
        "mid:none\n",
        "some:n\n",
    );
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_depth4_str_option_values_and_lists() {
    let temp = TempDir::new("library-depth4-str-option-values-lists");
    let source = temp.path().join("owned_depth4_str_option.octo");
    fs::write(
        &source,
        r#"export "C" def opt4str_echo(x: Option[Option[Option[Option[Str]]]]) -> Option[Option[Option[Option[Str]]]]:
    return x

export "C" def opt4str_make(which: Int) -> Option[Option[Option[Option[Str]]]]:
    if which == 0:
        return Some(Some(Some(Some("in" + "!"))))
    if which == 1:
        return Some(Some(Some(None)))
    if which == 2:
        return Some(Some(None))
    if which == 3:
        return Some(None)
    return None

export "C" def opt4str_wrap(x: Option[Option[Option[Option[Str]]]]) -> Option[Option[Option[Option[Str]]]]:
    match x:
        case Some(l3):
            match l3:
                case Some(l2):
                    match l2:
                        case Some(inner):
                            match inner:
                                case Some(s):
                                    return Some(Some(Some(Some("<" + s + ">"))))
                                case None:
                                    return Some(Some(Some(None)))
                        case None:
                            return Some(Some(None))
                case None:
                    return Some(None)
        case None:
            return None

export "C" def opt4str_len(x: Option[Option[Option[Option[Str]]]]) -> Int:
    match x:
        case Some(l3):
            match l3:
                case Some(l2):
                    match l2:
                        case Some(inner):
                            match inner:
                                case Some(s):
                                    return len(s)
                                case None:
                                    return -4
                        case None:
                            return -3
                case None:
                    return -2
        case None:
            return -1

export "C" def opt4str_rows_echo(xs: List[Option[Option[Option[Option[Str]]]]]) -> List[Option[Option[Option[Option[Str]]]]]:
    return xs

export "C" def opt4str_rows_make() -> List[Option[Option[Option[Option[Str]]]]]:
    rows: List[Option[Option[Option[Option[Str]]]]] = [Some(Some(Some(Some("a" + "b")))), Some(Some(Some(None))), Some(Some(None)), Some(None), None]
    return rows

export "C" def opt4str_rows_score(xs: List[Option[Option[Option[Option[Str]]]]]) -> Int:
    total = 0
    for i in 0..len(xs):
        r: Option[Option[Option[Option[Str]]]] = xs[i].clone()
        match r:
            case Some(l3):
                match l3:
                    case Some(l2):
                        match l2:
                            case Some(inner):
                                match inner:
                                    case Some(s):
                                        total += len(s)
                                    case None:
                                        total += 1000
                            case None:
                                total += 100
                    case None:
                        total += 10
            case None:
                total += 1
    return total
"#,
    )
    .expect("write depth-4 str option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libopt4strown.a");
    let llvm_archive = temp.path().join("libopt4strllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct COptStr { tag: i64, ptr: i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptOptStr { tag: i64, inner: COptStr }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptOptOptStr { tag: i64, inner: COptOptStr }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptOptOptOptStr { tag: i64, inner: COptOptOptStr }
#[repr(C)]
struct COptOptOptOptStrList { ptr: *mut COptOptOptOptStr, len: i64 }
unsafe extern "C" {
    fn opt4str_echo(x: COptOptOptOptStr) -> COptOptOptOptStr;
    fn opt4str_make(which: i64) -> COptOptOptOptStr;
    fn opt4str_wrap(x: COptOptOptOptStr) -> COptOptOptOptStr;
    fn opt4str_len(x: COptOptOptOptStr) -> i64;
    fn opt4str_rows_echo(xs: COptOptOptOptStrList) -> COptOptOptOptStrList;
    fn opt4str_rows_make() -> COptOptOptOptStrList;
    fn opt4str_rows_score(xs: COptOptOptOptStrList) -> i64;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> String {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    String::from_utf8(bytes).expect("utf-8")
}
fn some_some_some_some(bytes: &[u8]) -> COptOptOptOptStr {
    let (ptr, len) = own_bytes(bytes);
    COptOptOptOptStr {
        tag: 0,
        inner: COptOptOptStr {
            tag: 0,
            inner: COptOptStr { tag: 0, inner: COptStr { tag: 0, ptr, len } },
        },
    }
}
fn some_some_some_none() -> COptOptOptOptStr {
    COptOptOptOptStr {
        tag: 0,
        inner: COptOptOptStr {
            tag: 0,
            inner: COptOptStr { tag: 0, inner: COptStr { tag: 1, ptr: 0, len: 0 } },
        },
    }
}
fn some_some_none() -> COptOptOptOptStr {
    COptOptOptOptStr {
        tag: 0,
        inner: COptOptOptStr {
            tag: 0,
            inner: COptOptStr { tag: 1, inner: COptStr { tag: 0, ptr: 0, len: 0 } },
        },
    }
}
fn some_none() -> COptOptOptOptStr {
    COptOptOptOptStr {
        tag: 0,
        inner: COptOptOptStr {
            tag: 1,
            inner: COptOptStr { tag: 0, inner: COptStr { tag: 0, ptr: 0, len: 0 } },
        },
    }
}
fn none_garbage() -> COptOptOptOptStr {
    COptOptOptOptStr {
        tag: 3,
        inner: COptOptOptStr {
            tag: 5,
            inner: COptOptStr { tag: 7, inner: COptStr { tag: 9, ptr: 99, len: 77 } },
        },
    }
}
fn show(value: COptOptOptOptStr) -> String {
    if value.tag != 0 {
        return format!(
            "none:{},{},{},{},{}",
            value.inner.tag,
            value.inner.inner.tag,
            value.inner.inner.inner.tag,
            value.inner.inner.inner.ptr,
            value.inner.inner.inner.len
        );
    }
    if value.inner.tag != 0 {
        return format!(
            "some_none:{},{},{},{}",
            value.inner.inner.tag,
            value.inner.inner.inner.tag,
            value.inner.inner.inner.ptr,
            value.inner.inner.inner.len
        );
    }
    if value.inner.inner.tag != 0 {
        return format!(
            "some_some_none:{},{},{}",
            value.inner.inner.inner.tag,
            value.inner.inner.inner.ptr,
            value.inner.inner.inner.len
        );
    }
    if value.inner.inner.inner.tag == 0 {
        format!(
            "some(some(some(some:{})))",
            take_bytes(value.inner.inner.inner.ptr, value.inner.inner.inner.len)
        )
    } else {
        format!(
            "some(some(some(none:{}:{},{})))",
            value.inner.inner.inner.tag,
            value.inner.inner.inner.ptr,
            value.inner.inner.inner.len
        )
    }
}
fn alloc_rows(rows: &[COptOptOptOptStr]) -> COptOptOptOptStrList {
    let ptr = unsafe { octo_alloc((rows.len() * 48) as i64) } as *mut COptOptOptOptStr;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptOptOptOptStrList { ptr, len: rows.len() as i64 }
}
fn take_rows(list: COptOptOptOptStrList) -> String {
    let rows: Vec<COptOptOptOptStr> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    let rendered = rows.iter().map(|row| show(*row)).collect::<Vec<_>>().join(";");
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rendered
}
fn main() {
    unsafe {
        println!("echo_some={}", show(opt4str_echo(some_some_some_some(b"hi"))));
        println!("echo_deep_none={}", show(opt4str_echo(some_some_some_none())));
        println!("echo_none2={}", show(opt4str_echo(some_some_none())));
        println!("echo_none3={}", show(opt4str_echo(some_none())));
        println!("echo_none={}", show(opt4str_echo(none_garbage())));
        for which in 0..5 {
            println!("m{}={}", which, show(opt4str_make(which)));
        }
        println!("wrap_some={}", show(opt4str_wrap(some_some_some_some(b"x"))));
        println!("wrap_deep_none={}", show(opt4str_wrap(some_some_some_none())));
        println!("wrap_none2={}", show(opt4str_wrap(some_some_none())));
        println!("wrap_none3={}", show(opt4str_wrap(some_none())));
        println!("wrap_none={}", show(opt4str_wrap(none_garbage())));
        println!("len_some={}", opt4str_len(some_some_some_some(b"abc")));
        println!("len_deep_none={}", opt4str_len(some_some_some_none()));
        println!("len_none2={}", opt4str_len(some_some_none()));
        println!("len_none3={}", opt4str_len(some_none()));
        println!("len_none={}", opt4str_len(none_garbage()));
        let rows_in = alloc_rows(&[
            some_some_some_some(b"ab"),
            some_some_some_none(),
            some_some_none(),
            some_none(),
            none_garbage(),
        ]);
        println!("rows_echo={}", take_rows(opt4str_rows_echo(rows_in)));
        println!("rows_make={}", take_rows(opt4str_rows_make()));
        let rows_score = alloc_rows(&[
            some_some_some_some(b"ab"),
            some_some_some_none(),
            some_some_none(),
            some_none(),
            none_garbage(),
        ]);
        println!("rows_score={}", opt4str_rows_score(rows_score));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write depth-4 str option host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=opt4strown", "host-owned");
    let llvm_host = compile_host("static=opt4strllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = concat!(
        "echo_some=some(some(some(some:hi)))\n",
        "echo_deep_none=some(some(some(none:1:0,0)))\n",
        "echo_none2=some_some_none:0,0,0\n",
        "echo_none3=some_none:0,0,0,0\n",
        "echo_none=none:0,0,0,0,0\n",
        "m0=some(some(some(some:in!)))\n",
        "m1=some(some(some(none:1:0,0)))\n",
        "m2=some_some_none:0,0,0\n",
        "m3=some_none:0,0,0,0\n",
        "m4=none:0,0,0,0,0\n",
        "wrap_some=some(some(some(some:<x>)))\n",
        "wrap_deep_none=some(some(some(none:1:0,0)))\n",
        "wrap_none2=some_some_none:0,0,0\n",
        "wrap_none3=some_none:0,0,0,0\n",
        "wrap_none=none:0,0,0,0,0\n",
        "len_some=3\n",
        "len_deep_none=-4\n",
        "len_none2=-3\n",
        "len_none3=-2\n",
        "len_none=-1\n",
        "rows_echo=some(some(some(some:ab)));some(some(some(none:1:0,0)));some_some_none:0,0,0;some_none:0,0,0,0;none:0,0,0,0,0\n",
        "rows_make=some(some(some(some:ab)));some(some(some(none:1:0,0)));some_some_none:0,0,0;some_none:0,0,0,0;none:0,0,0,0,0\n",
        "rows_score=1113\n",
    );
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_depth4_str_options_match_llvm() {
    let temp = TempDir::new("extern-depth4-str-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptStr { pub tag: i64, pub ptr: i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptOptStr { pub tag: i64, pub inner: COptStr }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptOptOptStr { pub tag: i64, pub inner: COptOptStr }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptOptOptOptStr { pub tag: i64, pub inner: COptOptOptStr }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptOptOptOptStrList { pub ptr: *mut COptOptOptOptStr, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> Vec<u8> {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    bytes
}
fn some_some_some_some(bytes: &[u8]) -> COptOptOptOptStr {
    let (ptr, len) = own_bytes(bytes);
    COptOptOptOptStr {
        tag: 0,
        inner: COptOptOptStr {
            tag: 0,
            inner: COptOptStr { tag: 0, inner: COptStr { tag: 0, ptr, len } },
        },
    }
}
fn some_some_some_none() -> COptOptOptOptStr {
    COptOptOptOptStr {
        tag: 0,
        inner: COptOptOptStr {
            tag: 0,
            inner: COptOptStr { tag: 0, inner: COptStr { tag: 1, ptr: 0, len: 0 } },
        },
    }
}
fn some_some_none() -> COptOptOptOptStr {
    COptOptOptOptStr {
        tag: 0,
        inner: COptOptOptStr {
            tag: 0,
            inner: COptOptStr { tag: 1, inner: COptStr { tag: 0, ptr: 0, len: 0 } },
        },
    }
}
fn some_none() -> COptOptOptOptStr {
    COptOptOptOptStr {
        tag: 0,
        inner: COptOptOptStr {
            tag: 1,
            inner: COptOptStr { tag: 0, inner: COptStr { tag: 0, ptr: 0, len: 0 } },
        },
    }
}
fn none_raw() -> COptOptOptOptStr {
    COptOptOptOptStr {
        tag: 7,
        inner: COptOptOptStr {
            tag: 9,
            inner: COptOptStr { tag: 11, inner: COptStr { tag: 13, ptr: 15, len: 17 } },
        },
    }
}
fn make_rows(rows: &[COptOptOptOptStr]) -> COptOptOptOptStrList {
    let ptr = unsafe { octo_alloc((rows.len() * 48) as i64) } as *mut COptOptOptOptStr;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptOptOptOptStrList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt4str_make(which: i64) -> COptOptOptOptStr {
    if which == 0 {
        return some_some_some_some(b"made!");
    }
    if which == 1 {
        return some_some_some_none();
    }
    if which == 2 {
        return some_some_none();
    }
    if which == 3 {
        return some_none();
    }
    none_raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt4str_wrap(x: COptOptOptOptStr) -> COptOptOptOptStr {
    if x.tag != 0 {
        return none_raw();
    }
    if x.inner.tag != 0 {
        return some_none();
    }
    if x.inner.inner.tag != 0 {
        return some_some_none();
    }
    if x.inner.inner.inner.tag != 0 {
        return some_some_some_none();
    }
    let old = take_bytes(x.inner.inner.inner.ptr, x.inner.inner.inner.len);
    let mut out = Vec::with_capacity(old.len() + 2);
    out.push(b'[');
    out.extend_from_slice(&old);
    out.push(b']');
    some_some_some_some(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt4str_len(x: COptOptOptOptStr) -> i64 {
    if x.tag != 0 {
        return -1;
    }
    if x.inner.tag != 0 {
        return -2;
    }
    if x.inner.inner.tag != 0 {
        return -3;
    }
    if x.inner.inner.inner.tag != 0 {
        return -4;
    }
    take_bytes(x.inner.inner.inner.ptr, x.inner.inner.inner.len).len() as i64
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt4str_rows_make() -> COptOptOptOptStrList {
    let rows = [
        some_some_some_some(b"hi"),
        some_some_some_none(),
        some_some_none(),
        some_none(),
        none_raw(),
    ];
    make_rows(&rows)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt4str_rows_flip(xs: COptOptOptOptStrList) -> COptOptOptOptStrList {
    let mut out = Vec::with_capacity(xs.len as usize);
    for index in 0..xs.len as usize {
        let row = unsafe { *xs.ptr.add(index) };
        if row.tag != 0 {
            out.push(some_some_some_some(b"n"));
        } else if row.inner.tag != 0 {
            out.push(some_none());
        } else if row.inner.inner.tag != 0 {
            out.push(some_some_none());
        } else if row.inner.inner.inner.tag != 0 {
            out.push(some_some_some_none());
        } else {
            let old = take_bytes(row.inner.inner.inner.ptr, row.inner.inner.inner.len);
            let mut bytes = Vec::with_capacity(old.len() + 2);
            bytes.push(b'<');
            bytes.extend_from_slice(&old);
            bytes.push(b'>');
            out.push(some_some_some_some(&bytes));
        }
    }
    unsafe { octo_free(xs.ptr as *mut u8) };
    make_rows(&out)
}
"#,
    )
    .expect("write depth-4 str option bridge");
    let bridge = temp.path().join("libocto_opt4str_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_opt4str.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt4str_make(which: Int) -> Option[Option[Option[Option[Str]]]]
    def rs_opt4str_wrap(x: Option[Option[Option[Option[Str]]]]) -> Option[Option[Option[Option[Str]]]]
    def rs_opt4str_len(x: Option[Option[Option[Option[Str]]]]) -> Int
    def rs_opt4str_rows_make() -> List[Option[Option[Option[Option[Str]]]]]
    def rs_opt4str_rows_flip(xs: List[Option[Option[Option[Option[Str]]]]]) -> List[Option[Option[Option[Option[Str]]]]]

def show(x: Option[Option[Option[Option[Str]]]]):
    match x:
        case Some(l3):
            match l3:
                case Some(l2):
                    match l2:
                        case Some(inner):
                            match inner:
                                case Some(s):
                                    print("some:" + s)
                                case None:
                                    print("deep:none")
                        case None:
                            print("none2")
                case None:
                    print("none3")
        case None:
            print("none")

def show_rows(rows: List[Option[Option[Option[Option[Str]]]]]):
    for i in 0..len(rows):
        r: Option[Option[Option[Option[Str]]]] = rows[i].clone()
        show(r)

def main():
    for k in 0..5:
        show(rs_opt4str_make(k))
        show(rs_opt4str_make(k))
    show(Some(Some(Some(Some("a" + "b")))))
    show(Some(Some(Some(None))))
    show(Some(Some(None)))
    show(Some(None))
    show(None)
    show(rs_opt4str_wrap(Some(Some(Some(Some("x"))))))
    show(rs_opt4str_wrap(Some(Some(Some(None)))))
    show(rs_opt4str_wrap(Some(Some(None))))
    show(rs_opt4str_wrap(Some(None)))
    show(rs_opt4str_wrap(None))
    print(rs_opt4str_len(Some(Some(Some(Some("abcd"))))))
    print(rs_opt4str_len(Some(Some(Some(None)))))
    print(rs_opt4str_len(Some(Some(None))))
    print(rs_opt4str_len(Some(None)))
    print(rs_opt4str_len(None))
    made: List[Option[Option[Option[Option[Str]]]]] = rs_opt4str_rows_make()
    show_rows(made)
    rows: List[Option[Option[Option[Option[Str]]]]] = [Some(Some(Some(Some("a" + "b")))), Some(Some(Some(None))), Some(Some(None)), Some(None), None]
    flipped: List[Option[Option[Option[Option[Str]]]]] = rs_opt4str_rows_flip(rows)
    show_rows(flipped)
"#,
    )
    .expect("write extern depth-4 str option fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = concat!(
        "some:made!\n",
        "some:made!\n",
        "deep:none\n",
        "deep:none\n",
        "none2\n",
        "none2\n",
        "none3\n",
        "none3\n",
        "none\n",
        "none\n",
        "some:ab\n",
        "deep:none\n",
        "none2\n",
        "none3\n",
        "none\n",
        "some:[x]\n",
        "deep:none\n",
        "none2\n",
        "none3\n",
        "none\n",
        "4\n",
        "-4\n",
        "-3\n",
        "-2\n",
        "-1\n",
        "some:hi\n",
        "deep:none\n",
        "none2\n",
        "none3\n",
        "none\n",
        "some:<ab>\n",
        "deep:none\n",
        "none2\n",
        "none3\n",
        "some:n\n",
    );
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_depth5_str_option_values_and_lists() {
    let temp = TempDir::new("library-depth5-str-option-values-lists");
    let source = temp.path().join("owned_depth5_str_option.octo");
    fs::write(
        &source,
        r#"export "C" def opt5str_echo(x: Option[Option[Option[Option[Option[Str]]]]]) -> Option[Option[Option[Option[Option[Str]]]]]:
    return x

export "C" def opt5str_make(which: Int) -> Option[Option[Option[Option[Option[Str]]]]]:
    if which == 0:
        return Some(Some(Some(Some(Some("in" + "!")))))
    if which == 1:
        return Some(Some(Some(Some(None))))
    if which == 2:
        return Some(Some(Some(None)))
    if which == 3:
        return Some(Some(None))
    if which == 4:
        return Some(None)
    return None

export "C" def opt5str_rows_echo(xs: List[Option[Option[Option[Option[Option[Str]]]]]]) -> List[Option[Option[Option[Option[Option[Str]]]]]]:
    return xs

export "C" def opt5str_rows_make() -> List[Option[Option[Option[Option[Option[Str]]]]]]:
    rows: List[Option[Option[Option[Option[Option[Str]]]]]] = [Some(Some(Some(Some(Some("a" + "b"))))), Some(Some(Some(Some(None)))), None]
    return rows
"#,
    )
    .expect("write depth-5 str option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libopt5strown.a");
    let llvm_archive = temp.path().join("libopt5strllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct L1 { tag: i64, ptr: i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct L2 { tag: i64, inner: L1 }
#[repr(C)]
#[derive(Clone, Copy)]
struct L3 { tag: i64, inner: L2 }
#[repr(C)]
#[derive(Clone, Copy)]
struct L4 { tag: i64, inner: L3 }
#[repr(C)]
#[derive(Clone, Copy)]
struct L5 { tag: i64, inner: L4 }
#[repr(C)]
struct L5List { ptr: *mut L5, len: i64 }
unsafe extern "C" {
    fn opt5str_echo(x: L5) -> L5;
    fn opt5str_make(which: i64) -> L5;
    fn opt5str_rows_echo(xs: L5List) -> L5List;
    fn opt5str_rows_make() -> L5List;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> String {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    String::from_utf8(bytes).expect("utf-8")
}
fn some5(bytes: &[u8]) -> L5 {
    let (ptr, len) = own_bytes(bytes);
    L5 { tag: 0, inner: L4 { tag: 0, inner: L3 { tag: 0, inner: L2 { tag: 0, inner: L1 { tag: 0, ptr, len } } } } }
}
fn some4_none() -> L5 {
    L5 { tag: 0, inner: L4 { tag: 0, inner: L3 { tag: 0, inner: L2 { tag: 0, inner: L1 { tag: 1, ptr: 0, len: 0 } } } } }
}
fn some3_none() -> L5 {
    L5 { tag: 0, inner: L4 { tag: 0, inner: L3 { tag: 0, inner: L2 { tag: 1, inner: L1 { tag: 0, ptr: 0, len: 0 } } } } }
}
fn some2_none() -> L5 {
    L5 { tag: 0, inner: L4 { tag: 0, inner: L3 { tag: 1, inner: L2 { tag: 0, inner: L1 { tag: 0, ptr: 0, len: 0 } } } } }
}
fn some1_none() -> L5 {
    L5 { tag: 0, inner: L4 { tag: 1, inner: L3 { tag: 0, inner: L2 { tag: 0, inner: L1 { tag: 0, ptr: 0, len: 0 } } } } }
}
fn none_garbage() -> L5 {
    L5 { tag: 3, inner: L4 { tag: 5, inner: L3 { tag: 7, inner: L2 { tag: 9, inner: L1 { tag: 13, ptr: 15, len: 17 } } } } }
}
fn show(value: L5) -> String {
    let leaf = value.inner.inner.inner.inner;
    if value.tag == 0 && value.inner.tag == 0 && value.inner.inner.tag == 0 && value.inner.inner.inner.tag == 0 && leaf.tag == 0 {
        return format!("some(some(some(some(some:{}))))", take_bytes(leaf.ptr, leaf.len));
    }
    if value.tag == 0 && value.inner.tag == 0 && value.inner.inner.tag == 0 && value.inner.inner.inner.tag == 0 {
        return format!("some(some(some(some(none:{}:{},{}))))", leaf.tag, leaf.ptr, leaf.len);
    }
    format!(
        "tags:{},{},{},{},{}:{}:{},{}",
        value.tag,
        value.inner.tag,
        value.inner.inner.tag,
        value.inner.inner.inner.tag,
        leaf.tag,
        leaf.tag,
        leaf.ptr,
        leaf.len
    )
}
fn alloc_rows(rows: &[L5]) -> L5List {
    let ptr = unsafe { octo_alloc((rows.len() * 56) as i64) } as *mut L5;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    L5List { ptr, len: rows.len() as i64 }
}
fn take_rows(list: L5List) -> String {
    let rows: Vec<L5> = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    let rendered = rows.iter().map(|row| show(*row)).collect::<Vec<_>>().join(";");
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rendered
}
fn main() {
    unsafe {
        println!("echo_some={}", show(opt5str_echo(some5(b"hi"))));
        println!("echo_none4={}", show(opt5str_echo(some4_none())));
        println!("echo_none3={}", show(opt5str_echo(some3_none())));
        println!("echo_none2={}", show(opt5str_echo(some2_none())));
        println!("echo_none1={}", show(opt5str_echo(some1_none())));
        println!("echo_none={}", show(opt5str_echo(none_garbage())));
        for which in 0..6 {
            println!("m{}={}", which, show(opt5str_make(which)));
        }
        let rows = [some5(b"ab"), some4_none(), none_garbage()];
        println!("rows_echo={}", take_rows(opt5str_rows_echo(alloc_rows(&rows))));
        println!("rows_make={}", take_rows(opt5str_rows_make()));
    }
    unsafe { octo_runtime_finish() };
}
"#,
    )
    .expect("write depth-5 str option host");
    let host_str = host_source.to_str().expect("utf-8 path");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| -> std::path::PathBuf {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(host_str)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=opt5strown", "host-owned");
    let llvm_host = compile_host("static=opt5strllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(stdout(&owned_ran), stdout(&llvm_ran));
    let expected = concat!(
        "echo_some=some(some(some(some(some:hi))))\n",
        "echo_none4=some(some(some(some(none:1:0,0))))\n",
        "echo_none3=tags:0,0,0,1,0:0:0,0\n",
        "echo_none2=tags:0,0,1,0,0:0:0,0\n",
        "echo_none1=tags:0,1,0,0,0:0:0,0\n",
        "echo_none=tags:1,0,0,0,0:0:0,0\n",
        "m0=some(some(some(some(some:in!))))\n",
        "m1=some(some(some(some(none:1:0,0))))\n",
        "m2=tags:0,0,0,1,0:0:0,0\n",
        "m3=tags:0,0,1,0,0:0:0,0\n",
        "m4=tags:0,1,0,0,0:0:0,0\n",
        "m5=tags:1,0,0,0,0:0:0,0\n",
        "rows_echo=some(some(some(some(some:ab))));some(some(some(some(none:1:0,0))));tags:1,0,0,0,0:0:0,0\n",
        "rows_make=some(some(some(some(some:ab))));some(some(some(some(none:1:0,0))));tags:1,0,0,0,0:0:0,0\n",
    );
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_depth5_str_options_match_llvm() {
    let temp = TempDir::new("extern-depth5-str-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct L1 { pub tag: i64, pub ptr: i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct L2 { pub tag: i64, pub inner: L1 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct L3 { pub tag: i64, pub inner: L2 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct L4 { pub tag: i64, pub inner: L3 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct L5 { pub tag: i64, pub inner: L4 }
#[repr(C)]
pub struct L5List { pub ptr: *mut L5, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> Vec<u8> {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    bytes
}
fn some5(bytes: &[u8]) -> L5 {
    let (ptr, len) = own_bytes(bytes);
    L5 { tag: 0, inner: L4 { tag: 0, inner: L3 { tag: 0, inner: L2 { tag: 0, inner: L1 { tag: 0, ptr, len } } } } }
}
fn some4_none() -> L5 {
    L5 { tag: 0, inner: L4 { tag: 0, inner: L3 { tag: 0, inner: L2 { tag: 0, inner: L1 { tag: 1, ptr: 0, len: 0 } } } } }
}
fn some3_none() -> L5 {
    L5 { tag: 0, inner: L4 { tag: 0, inner: L3 { tag: 0, inner: L2 { tag: 1, inner: L1 { tag: 0, ptr: 0, len: 0 } } } } }
}
fn some2_none() -> L5 {
    L5 { tag: 0, inner: L4 { tag: 0, inner: L3 { tag: 1, inner: L2 { tag: 0, inner: L1 { tag: 0, ptr: 0, len: 0 } } } } }
}
fn some1_none() -> L5 {
    L5 { tag: 0, inner: L4 { tag: 1, inner: L3 { tag: 0, inner: L2 { tag: 0, inner: L1 { tag: 0, ptr: 0, len: 0 } } } } }
}
fn none_raw() -> L5 {
    L5 { tag: 7, inner: L4 { tag: 9, inner: L3 { tag: 11, inner: L2 { tag: 13, inner: L1 { tag: 15, ptr: 17, len: 19 } } } } }
}
fn make_rows(rows: &[L5]) -> L5List {
    let ptr = unsafe { octo_alloc((rows.len() * 56) as i64) } as *mut L5;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    L5List { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt5str_make(which: i64) -> L5 {
    if which == 0 {
        return some5(b"made!");
    }
    if which == 1 {
        return some4_none();
    }
    if which == 2 {
        return some3_none();
    }
    if which == 3 {
        return some2_none();
    }
    if which == 4 {
        return some1_none();
    }
    none_raw()
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt5str_wrap(x: L5) -> L5 {
    if x.tag != 0 {
        return none_raw();
    }
    if x.inner.tag != 0 {
        return some1_none();
    }
    if x.inner.inner.tag != 0 {
        return some2_none();
    }
    if x.inner.inner.inner.tag != 0 {
        return some3_none();
    }
    let leaf = x.inner.inner.inner.inner;
    if leaf.tag != 0 {
        return some4_none();
    }
    let old = take_bytes(leaf.ptr, leaf.len);
    let mut out = Vec::with_capacity(old.len() + 2);
    out.push(b'[');
    out.extend_from_slice(&old);
    out.push(b']');
    some5(&out)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt5str_len(x: L5) -> i64 {
    if x.tag != 0 {
        return -1;
    }
    if x.inner.tag != 0 {
        return -2;
    }
    if x.inner.inner.tag != 0 {
        return -3;
    }
    if x.inner.inner.inner.tag != 0 {
        return -4;
    }
    let leaf = x.inner.inner.inner.inner;
    if leaf.tag != 0 {
        return -5;
    }
    take_bytes(leaf.ptr, leaf.len).len() as i64
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt5str_rows_make() -> L5List {
    let rows = [some5(b"hi"), some4_none(), some1_none(), none_raw()];
    make_rows(&rows)
}
"#,
    )
    .expect("write depth-5 str option bridge");
    let bridge = temp.path().join("libocto_opt5str_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_opt5str.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt5str_make(which: Int) -> Option[Option[Option[Option[Option[Str]]]]]
    def rs_opt5str_wrap(x: Option[Option[Option[Option[Option[Str]]]]]) -> Option[Option[Option[Option[Option[Str]]]]]
    def rs_opt5str_len(x: Option[Option[Option[Option[Option[Str]]]]]) -> Int
    def rs_opt5str_rows_make() -> List[Option[Option[Option[Option[Option[Str]]]]]]

def show(x: Option[Option[Option[Option[Option[Str]]]]]):
    match x:
        case Some(l4):
            match l4:
                case Some(l3):
                    match l3:
                        case Some(l2):
                            match l2:
                                case Some(inner):
                                    match inner:
                                        case Some(s):
                                            print("some:" + s)
                                        case None:
                                            print("deep:none")
                                case None:
                                    print("none2")
                        case None:
                            print("none3")
                case None:
                    print("none4")
        case None:
            print("none")

def show_rows(rows: List[Option[Option[Option[Option[Option[Str]]]]]]):
    for i in 0..len(rows):
        r: Option[Option[Option[Option[Option[Str]]]]] = rows[i].clone()
        show(r)

def main():
    for k in 0..6:
        show(rs_opt5str_make(k))
        show(rs_opt5str_make(k))
    show(Some(Some(Some(Some(Some("a" + "b"))))))
    show(Some(Some(Some(Some(None)))))
    show(Some(Some(Some(None))))
    show(Some(Some(None)))
    show(Some(None))
    show(None)
    show(rs_opt5str_wrap(Some(Some(Some(Some(Some("x")))))))
    show(rs_opt5str_wrap(Some(Some(Some(Some(None))))))
    show(rs_opt5str_wrap(Some(Some(Some(None)))))
    show(rs_opt5str_wrap(Some(Some(None))))
    show(rs_opt5str_wrap(Some(None)))
    show(rs_opt5str_wrap(None))
    print(rs_opt5str_len(Some(Some(Some(Some(Some("abcd")))))))
    print(rs_opt5str_len(Some(Some(Some(Some(None))))))
    print(rs_opt5str_len(Some(Some(Some(None)))))
    print(rs_opt5str_len(Some(Some(None))))
    print(rs_opt5str_len(Some(None)))
    print(rs_opt5str_len(None))
    made: List[Option[Option[Option[Option[Option[Str]]]]]] = rs_opt5str_rows_make()
    show_rows(made)
"#,
    )
    .expect("write extern depth-5 str option fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = concat!(
        "some:made!\n",
        "some:made!\n",
        "deep:none\n",
        "deep:none\n",
        "none2\n",
        "none2\n",
        "none3\n",
        "none3\n",
        "none4\n",
        "none4\n",
        "none\n",
        "none\n",
        "some:ab\n",
        "deep:none\n",
        "none2\n",
        "none3\n",
        "none4\n",
        "none\n",
        "some:[x]\n",
        "deep:none\n",
        "none2\n",
        "none3\n",
        "none4\n",
        "none\n",
        "4\n",
        "-5\n",
        "-4\n",
        "-3\n",
        "-2\n",
        "-1\n",
        "some:hi\n",
        "deep:none\n",
        "none4\n",
        "none\n",
    );
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_option_str_result_options_and_lists() {
    let temp = TempDir::new("library-option-str-result-options");
    let source = temp.path().join("owned_option_str_result_option.octo");
    fs::write(
        &source,
        r#"export "C" def op_echo(x: Option[Result[Option[Str], Str]]) -> Option[Result[Option[Str], Str]]:
    return x

export "C" def op_make(which: Int) -> Option[Result[Option[Str], Str]]:
    if which == 0:
        return Some(Ok(Some("ok" + "!")))
    if which == 1:
        return Some(Ok(None))
    if which == 2:
        return Some(Err("bad" + "!"))
    return None

export "C" def op_code(x: Option[Result[Option[Str], Str]]) -> Int:
    match x:
        case Some(r):
            match r:
                case Ok(inner):
                    match inner:
                        case Some(s):
                            return len(s)
                        case None:
                            return -1
                case Err(s):
                    return 100 + len(s)
        case None:
            return -2

export "C" def op_rows_echo(xs: List[Option[Result[Option[Str], Str]]]) -> List[Option[Result[Option[Str], Str]]]:
    return xs

export "C" def op_rows_make() -> List[Option[Result[Option[Str], Str]]]:
    rows: List[Option[Result[Option[Str], Str]]] = [Some(Ok(Some("a" + "b"))), Some(Ok(None)), Some(Err("c" + "d")), None]
    return rows

export "C" def op_nested_echo(xs: List[List[Option[Result[Option[Str], Str]]]]) -> List[List[Option[Result[Option[Str], Str]]]]:
    return xs

export "C" def op_opt_list_echo(x: Option[List[Option[Result[Option[Str], Str]]]]) -> Option[List[Option[Result[Option[Str], Str]]]]:
    return x

export "C" def ep_echo(x: Option[Result[Str, Option[Str]]]) -> Option[Result[Str, Option[Str]]]:
    return x

export "C" def ep_make(which: Int) -> Option[Result[Str, Option[Str]]]:
    if which == 0:
        return Some(Ok("yes" + "!"))
    if which == 1:
        return Some(Err(Some("bad" + "!")))
    if which == 2:
        return Some(Err(None))
    return None

export "C" def ep_code(x: Option[Result[Str, Option[Str]]]) -> Int:
    match x:
        case Some(r):
            match r:
                case Ok(s):
                    return len(s)
                case Err(inner):
                    match inner:
                        case Some(s):
                            return 100 + len(s)
                        case None:
                            return -1
        case None:
            return -2

export "C" def ep_rows_echo(xs: List[Option[Result[Str, Option[Str]]]]) -> List[Option[Result[Str, Option[Str]]]]:
    return xs

export "C" def ep_rows_make() -> List[Option[Result[Str, Option[Str]]]]:
    rows: List[Option[Result[Str, Option[Str]]]] = [Some(Ok("a" + "b")), Some(Err(Some("c" + "d"))), Some(Err(None)), None]
    return rows

export "C" def ep_nested_echo(xs: List[List[Option[Result[Str, Option[Str]]]]]) -> List[List[Option[Result[Str, Option[Str]]]]]:
    return xs

export "C" def ep_opt_list_echo(x: Option[List[Option[Result[Str, Option[Str]]]]]) -> Option[List[Option[Result[Str, Option[Str]]]]]:
    return x

export "C" def sym_echo(x: Option[Result[Option[Str], Option[Str]]]) -> Option[Result[Option[Str], Option[Str]]]:
    return x

export "C" def sym_make(which: Int) -> Option[Result[Option[Str], Option[Str]]]:
    if which == 0:
        return Some(Ok(Some("a" + "b")))
    if which == 1:
        return Some(Ok(None))
    if which == 2:
        return Some(Err(Some("c" + "d")))
    if which == 3:
        return Some(Err(None))
    return None

export "C" def sym_rows_echo(xs: List[Option[Result[Option[Str], Option[Str]]]]) -> List[Option[Result[Option[Str], Option[Str]]]]:
    return xs
"#,
    )
    .expect("write option option-str result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("liboptoptstrresown.a");
    let llvm_archive = temp.path().join("liboptoptstrresllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let _runtime = host_runtime(&temp);
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CStrOpt { tag: i64, ptr: i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResOpt { tag: i64, inner: CStrOpt }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptResOpt { tag: i64, inner: CResOpt }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptResOptList { ptr: *mut COptResOpt, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptResOptGrid { ptr: *mut COptResOptList, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptRows { tag: i64, value: COptResOptList }
unsafe extern "C" {
    fn op_echo(x: COptResOpt) -> COptResOpt;
    fn op_make(which: i64) -> COptResOpt;
    fn op_code(x: COptResOpt) -> i64;
    fn op_rows_echo(xs: COptResOptList) -> COptResOptList;
    fn op_rows_make() -> COptResOptList;
    fn op_nested_echo(xs: COptResOptGrid) -> COptResOptGrid;
    fn op_opt_list_echo(x: COptRows) -> COptRows;
    fn ep_echo(x: COptResOpt) -> COptResOpt;
    fn ep_make(which: i64) -> COptResOpt;
    fn ep_code(x: COptResOpt) -> i64;
    fn ep_rows_echo(xs: COptResOptList) -> COptResOptList;
    fn ep_rows_make() -> COptResOptList;
    fn ep_nested_echo(xs: COptResOptGrid) -> COptResOptGrid;
    fn ep_opt_list_echo(x: COptRows) -> COptRows;
    fn sym_echo(x: COptResOpt) -> COptResOpt;
    fn sym_make(which: i64) -> COptResOpt;
    fn sym_rows_echo(xs: COptResOptList) -> COptResOptList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_bytes(ptr: i64, len: i64) -> String {
    let bytes = if len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    unsafe { octo_free(ptr as *mut u8) };
    String::from_utf8(bytes).expect("utf-8")
}
fn some_ok_some(bytes: &[u8]) -> COptResOpt {
    let (ptr, len) = own_bytes(bytes);
    COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 0, ptr, len } } }
}
fn some_ok_none_garbage() -> COptResOpt {
    COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } } }
}
fn some_err_plain(bytes: &[u8]) -> COptResOpt {
    let (ptr, len) = own_bytes(bytes);
    COptResOpt { tag: 0, inner: CResOpt { tag: 7, inner: CStrOpt { tag: 9, ptr, len } } }
}
fn none_garbage() -> COptResOpt {
    COptResOpt { tag: 4, inner: CResOpt { tag: 3, inner: CStrOpt { tag: 2, ptr: 99, len: 77 } } }
}
fn ep_some_ok_plain(bytes: &[u8]) -> COptResOpt {
    let (ptr, len) = own_bytes(bytes);
    COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 7, ptr, len } } }
}
fn ep_some_err_some(bytes: &[u8]) -> COptResOpt {
    let (ptr, len) = own_bytes(bytes);
    COptResOpt { tag: 0, inner: CResOpt { tag: 5, inner: CStrOpt { tag: 0, ptr, len } } }
}
fn ep_some_err_none_garbage() -> COptResOpt {
    COptResOpt { tag: 0, inner: CResOpt { tag: 5, inner: CStrOpt { tag: 9, ptr: 11, len: 13 } } }
}
fn sym_some_ok_some(bytes: &[u8]) -> COptResOpt {
    some_ok_some(bytes)
}
fn sym_some_ok_none() -> COptResOpt {
    some_ok_none_garbage()
}
fn sym_some_err_some(bytes: &[u8]) -> COptResOpt {
    let (ptr, len) = own_bytes(bytes);
    COptResOpt { tag: 0, inner: CResOpt { tag: 5, inner: CStrOpt { tag: 0, ptr, len } } }
}
fn sym_some_err_none() -> COptResOpt {
    ep_some_err_none_garbage()
}
fn show_op(value: COptResOpt) -> String {
    if value.tag != 0 {
        return format!(
            "none:{}:{}:{},{}",
            value.inner.tag, value.inner.inner.tag, value.inner.inner.ptr, value.inner.inner.len
        );
    }
    if value.inner.tag == 0 {
        let opt = value.inner.inner;
        if opt.tag == 0 {
            format!("ok:some:{}", take_bytes(opt.ptr, opt.len))
        } else if opt.tag == 1 {
            "ok:none".to_string()
        } else {
            format!("ok:rawopt:{}", opt.tag)
        }
    } else {
        let plain = value.inner.inner;
        if plain.tag != 0 {
            format!("err:rawopt:{}", plain.tag)
        } else {
            format!("err:plain:{}", take_bytes(plain.ptr, plain.len))
        }
    }
}
fn show_ep(value: COptResOpt) -> String {
    if value.tag != 0 {
        return format!(
            "none:{}:{}:{},{}",
            value.inner.tag, value.inner.inner.tag, value.inner.inner.ptr, value.inner.inner.len
        );
    }
    if value.inner.tag == 0 {
        let plain = value.inner.inner;
        if plain.tag != 0 {
            format!("ok:rawopt:{}", plain.tag)
        } else {
            format!("ok:plain:{}", take_bytes(plain.ptr, plain.len))
        }
    } else {
        let opt = value.inner.inner;
        if opt.tag == 0 {
            format!("err:some:{}", take_bytes(opt.ptr, opt.len))
        } else if opt.tag == 1 {
            "err:none".to_string()
        } else {
            format!("err:rawopt:{}", opt.tag)
        }
    }
}
fn show_sym(value: COptResOpt) -> String {
    if value.tag != 0 {
        return format!(
            "none:{}:{}:{},{}",
            value.inner.tag, value.inner.inner.tag, value.inner.inner.ptr, value.inner.inner.len
        );
    }
    let opt = value.inner.inner;
    let side = if value.inner.tag == 0 { "ok" } else { "err" };
    if opt.tag == 0 {
        format!("{side}:some:{}", take_bytes(opt.ptr, opt.len))
    } else if opt.tag == 1 {
        format!("{side}:none")
    } else {
        format!("{side}:rawopt:{}", opt.tag)
    }
}
fn alloc_rows(rows: &[COptResOpt]) -> COptResOptList {
    let ptr = unsafe { octo_alloc((rows.len() * 40) as i64) } as *mut COptResOpt;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptResOptList { ptr, len: rows.len() as i64 }
}
fn take_rows(rows: COptResOptList) -> Vec<COptResOpt> {
    let out: Vec<COptResOpt> = if rows.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(rows.ptr, rows.len as usize) }.to_vec()
    };
    if !rows.ptr.is_null() {
        unsafe { octo_free(rows.ptr as *mut u8) };
    }
    out
}
fn take_rows_op(rows: COptResOptList) -> String {
    take_rows(rows).iter().map(|row| show_op(*row)).collect::<Vec<_>>().join(";")
}
fn take_rows_ep(rows: COptResOptList) -> String {
    take_rows(rows).iter().map(|row| show_ep(*row)).collect::<Vec<_>>().join(";")
}
fn take_rows_sym(rows: COptResOptList) -> String {
    take_rows(rows).iter().map(|row| show_sym(*row)).collect::<Vec<_>>().join(";")
}
fn alloc_grid(groups: &[Vec<COptResOpt>]) -> COptResOptGrid {
    let ptr = unsafe { octo_alloc((groups.len() * 16) as i64) } as *mut COptResOptList;
    for (index, group) in groups.iter().enumerate() {
        unsafe { ptr.add(index).write(alloc_rows(group)) };
    }
    COptResOptGrid { ptr, len: groups.len() as i64 }
}
fn take_grid(grid: COptResOptGrid, ep: bool) -> String {
    let groups: Vec<COptResOptList> = if grid.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(grid.ptr, grid.len as usize) }.to_vec()
    };
    let rendered = groups
        .iter()
        .map(|group| {
            if ep {
                take_rows_ep(*group)
            } else {
                take_rows_op(*group)
            }
        })
        .collect::<Vec<_>>()
        .join("|");
    if !grid.ptr.is_null() {
        unsafe { octo_free(grid.ptr as *mut u8) };
    }
    rendered
}
fn take_opt_list(value: COptRows, ep: bool) -> String {
    if value.tag == 0 {
        let rows = if ep {
            take_rows_ep(value.value)
        } else {
            take_rows_op(value.value)
        };
        format!("some:{rows}")
    } else if value.tag == 1 {
        "none".to_string()
    } else {
        format!("rawtag:{}", value.tag)
    }
}
fn main() {
    unsafe {
        println!("op_echo_ok={}", show_op(op_echo(some_ok_some(b"hi"))));
        println!("op_echo_none={}", show_op(op_echo(some_ok_none_garbage())));
        println!("op_echo_err={}", show_op(op_echo(some_err_plain(b"oops"))));
        println!("op_echo_outer_none={}", show_op(op_echo(none_garbage())));
        for which in 0..4 {
            println!("op_m{}={}", which, show_op(op_make(which)));
        }
        println!("op_code_ok={}", op_code(some_ok_some(b"abc")));
        println!("op_code_none={}", op_code(some_ok_none_garbage()));
        println!("op_code_err={}", op_code(some_err_plain(b"wxyz")));
        println!("op_code_outer_none={}", op_code(none_garbage()));
        let rows = alloc_rows(&[
            some_ok_some(b"ab"),
            some_ok_none_garbage(),
            some_err_plain(b"cd"),
            none_garbage(),
        ]);
        println!("op_rows_echo={}", take_rows_op(op_rows_echo(rows)));
        println!("op_rows_make={}", take_rows_op(op_rows_make()));
        let grid = alloc_grid(&[vec![some_ok_some(b"pq"), some_err_plain(b"rs")], Vec::new()]);
        println!("op_nested_echo={}", take_grid(op_nested_echo(grid), false));
        let opt_rows = COptRows {
            tag: 0,
            value: alloc_rows(&[some_ok_some(b"xy"), some_err_plain(b"zw")]),
        };
        println!("op_opt_list={}", take_opt_list(op_opt_list_echo(opt_rows), false));
        let opt_none = COptRows {
            tag: 3,
            value: COptResOptList { ptr: std::ptr::null_mut(), len: 0 },
        };
        println!("op_opt_none={}", take_opt_list(op_opt_list_echo(opt_none), false));

        println!("ep_echo_ok={}", show_ep(ep_echo(ep_some_ok_plain(b"hi"))));
        println!("ep_echo_some={}", show_ep(ep_echo(ep_some_err_some(b"oops"))));
        println!("ep_echo_none={}", show_ep(ep_echo(ep_some_err_none_garbage())));
        println!("ep_echo_outer_none={}", show_ep(ep_echo(none_garbage())));
        for which in 0..4 {
            println!("ep_m{}={}", which, show_ep(ep_make(which)));
        }
        println!("ep_code_ok={}", ep_code(ep_some_ok_plain(b"abc")));
        println!("ep_code_some={}", ep_code(ep_some_err_some(b"wxyz")));
        println!("ep_code_none={}", ep_code(ep_some_err_none_garbage()));
        println!("ep_code_outer_none={}", ep_code(none_garbage()));
        let rows = alloc_rows(&[
            ep_some_ok_plain(b"ab"),
            ep_some_err_some(b"cd"),
            ep_some_err_none_garbage(),
            none_garbage(),
        ]);
        println!("ep_rows_echo={}", take_rows_ep(ep_rows_echo(rows)));
        println!("ep_rows_make={}", take_rows_ep(ep_rows_make()));
        let grid = alloc_grid(&[
            vec![ep_some_ok_plain(b"pq"), ep_some_err_some(b"rs")],
            Vec::new(),
        ]);
        println!("ep_nested_echo={}", take_grid(ep_nested_echo(grid), true));
        let opt_rows = COptRows {
            tag: 0,
            value: alloc_rows(&[ep_some_ok_plain(b"xy"), ep_some_err_some(b"zw")]),
        };
        println!("ep_opt_list={}", take_opt_list(ep_opt_list_echo(opt_rows), true));
        let opt_none = COptRows {
            tag: 3,
            value: COptResOptList { ptr: std::ptr::null_mut(), len: 0 },
        };
        println!("ep_opt_none={}", take_opt_list(ep_opt_list_echo(opt_none), true));

        println!("sym_echo_ok_some={}", show_sym(sym_echo(sym_some_ok_some(b"hi"))));
        println!("sym_echo_ok_none={}", show_sym(sym_echo(sym_some_ok_none())));
        println!("sym_echo_err_some={}", show_sym(sym_echo(sym_some_err_some(b"oops"))));
        println!("sym_echo_err_none={}", show_sym(sym_echo(sym_some_err_none())));
        println!("sym_echo_outer_none={}", show_sym(sym_echo(none_garbage())));
        for which in 0..5 {
            println!("sym_m{}={}", which, show_sym(sym_make(which)));
        }
        let rows = alloc_rows(&[
            sym_some_ok_some(b"pq"),
            sym_some_ok_none(),
            sym_some_err_some(b"rs"),
            sym_some_err_none(),
        ]);
        println!("sym_rows_echo={}", take_rows_sym(sym_rows_echo(rows)));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write option option-str result host fixture");
    let owned_host = compile_host_exe(&host_source, &temp, "static=optoptstrresown", "host-owned");
    let llvm_host = compile_host_exe(&host_source, &temp, "static=optoptstrresllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = concat!(
        "op_echo_ok=ok:some:hi\n",
        "op_echo_none=ok:none\n",
        "op_echo_err=err:plain:oops\n",
        "op_echo_outer_none=none:0:0:0,0\n",
        "op_m0=ok:some:ok!\n",
        "op_m1=ok:none\n",
        "op_m2=err:plain:bad!\n",
        "op_m3=none:0:0:0,0\n",
        "op_code_ok=3\n",
        "op_code_none=-1\n",
        "op_code_err=104\n",
        "op_code_outer_none=-2\n",
        "op_rows_echo=ok:some:ab;ok:none;err:plain:cd;none:0:0:0,0\n",
        "op_rows_make=ok:some:ab;ok:none;err:plain:cd;none:0:0:0,0\n",
        "op_nested_echo=ok:some:pq;err:plain:rs|\n",
        "op_opt_list=some:ok:some:xy;err:plain:zw\n",
        "op_opt_none=none\n",
        "ep_echo_ok=ok:plain:hi\n",
        "ep_echo_some=err:some:oops\n",
        "ep_echo_none=err:none\n",
        "ep_echo_outer_none=none:0:0:0,0\n",
        "ep_m0=ok:plain:yes!\n",
        "ep_m1=err:some:bad!\n",
        "ep_m2=err:none\n",
        "ep_m3=none:0:0:0,0\n",
        "ep_code_ok=3\n",
        "ep_code_some=104\n",
        "ep_code_none=-1\n",
        "ep_code_outer_none=-2\n",
        "ep_rows_echo=ok:plain:ab;err:some:cd;err:none;none:0:0:0,0\n",
        "ep_rows_make=ok:plain:ab;err:some:cd;err:none;none:0:0:0,0\n",
        "ep_nested_echo=ok:plain:pq;err:some:rs|\n",
        "ep_opt_list=some:ok:plain:xy;err:some:zw\n",
        "ep_opt_none=none\n",
        "sym_echo_ok_some=ok:some:hi\n",
        "sym_echo_ok_none=ok:none\n",
        "sym_echo_err_some=err:some:oops\n",
        "sym_echo_err_none=err:none\n",
        "sym_echo_outer_none=none:0:0:0,0\n",
        "sym_m0=ok:some:ab\n",
        "sym_m1=ok:none\n",
        "sym_m2=err:some:cd\n",
        "sym_m3=err:none\n",
        "sym_m4=none:0:0:0,0\n",
        "sym_rows_echo=ok:some:pq;ok:none;err:some:rs;err:none\n",
    );
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_option_str_result_option_values_match_llvm() {
    let temp = TempDir::new("extern-option-str-result-options");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStrOpt { pub tag: i64, pub ptr: i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CResOpt { pub tag: i64, pub inner: CStrOpt }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptResOpt { pub tag: i64, pub inner: CResOpt }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptResOptList { pub ptr: *mut COptResOpt, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptResOptGrid { pub ptr: *mut COptResOptList, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptRows { pub tag: i64, pub value: COptResOptList }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}
fn own_bytes(bytes: &[u8]) -> (i64, i64) {
    let ptr = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), ptr, bytes.len()) };
    }
    (ptr as i64, bytes.len() as i64)
}
fn take_len(ptr: i64, len: i64) -> i64 {
    if len != 0 {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    }
    unsafe { octo_free(ptr as *mut u8) };
    len
}
fn make_rows(rows: &[COptResOpt]) -> COptResOptList {
    let ptr = unsafe { octo_alloc((rows.len() * 40) as i64) } as *mut COptResOpt;
    for (index, row) in rows.iter().enumerate() {
        unsafe { ptr.add(index).write(*row) };
    }
    COptResOptList { ptr, len: rows.len() as i64 }
}
fn make_grid(groups: &[Vec<COptResOpt>]) -> COptResOptGrid {
    let ptr = unsafe { octo_alloc((groups.len() * 16) as i64) } as *mut COptResOptList;
    for (index, group) in groups.iter().enumerate() {
        unsafe { ptr.add(index).write(make_rows(group)) };
    }
    COptResOptGrid { ptr, len: groups.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_op_make(which: i64) -> COptResOpt {
    if which == 0 {
        let (ptr, len) = own_bytes(b"made!");
        return COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 0, ptr, len } } };
    }
    if which == 1 {
        return COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } } };
    }
    if which == 2 {
        let (ptr, len) = own_bytes(b"bad!");
        return COptResOpt { tag: 0, inner: CResOpt { tag: 4, inner: CStrOpt { tag: 7, ptr, len } } };
    }
    COptResOpt { tag: 9, inner: CResOpt { tag: 3, inner: CStrOpt { tag: 2, ptr: 11, len: 13 } } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_op_echo(x: COptResOpt) -> COptResOpt {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_op_code(x: COptResOpt) -> i64 {
    if x.tag != 0 {
        return -2;
    }
    if x.inner.tag != 0 {
        return 100 + take_len(x.inner.inner.ptr, x.inner.inner.len);
    }
    if x.inner.inner.tag != 0 {
        return -1;
    }
    take_len(x.inner.inner.ptr, x.inner.inner.len)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_op_rows_make() -> COptResOptList {
    let (pa, pb) = own_bytes(b"hi");
    let (qa, qb) = own_bytes(b"err");
    make_rows(&[
        COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 0, ptr: pa, len: pb } } },
        COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } } },
        COptResOpt { tag: 0, inner: CResOpt { tag: 4, inner: CStrOpt { tag: 7, ptr: qa, len: qb } } },
        COptResOpt { tag: 9, inner: CResOpt { tag: 3, inner: CStrOpt { tag: 2, ptr: 11, len: 13 } } },
    ])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_op_rows_echo(xs: COptResOptList) -> COptResOptList {
    xs
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_op_nested_echo(xs: COptResOptGrid) -> COptResOptGrid {
    xs
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_op_opt_list_echo(x: COptRows) -> COptRows {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_ep_make(which: i64) -> COptResOpt {
    if which == 0 {
        let (ptr, len) = own_bytes(b"made!");
        return COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 6, ptr, len } } };
    }
    if which == 1 {
        let (ptr, len) = own_bytes(b"bad!");
        return COptResOpt { tag: 0, inner: CResOpt { tag: 8, inner: CStrOpt { tag: 0, ptr, len } } };
    }
    if which == 2 {
        return COptResOpt { tag: 0, inner: CResOpt { tag: 3, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } } };
    }
    COptResOpt { tag: 9, inner: CResOpt { tag: 3, inner: CStrOpt { tag: 2, ptr: 11, len: 13 } } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_ep_echo(x: COptResOpt) -> COptResOpt {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_ep_code(x: COptResOpt) -> i64 {
    if x.tag != 0 {
        return -2;
    }
    if x.inner.tag == 0 {
        return take_len(x.inner.inner.ptr, x.inner.inner.len);
    }
    if x.inner.inner.tag != 0 {
        return -1;
    }
    100 + take_len(x.inner.inner.ptr, x.inner.inner.len)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_ep_rows_make() -> COptResOptList {
    let (pa, pb) = own_bytes(b"hi");
    let (qa, qb) = own_bytes(b"err");
    make_rows(&[
        COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 6, ptr: pa, len: pb } } },
        COptResOpt { tag: 0, inner: CResOpt { tag: 8, inner: CStrOpt { tag: 0, ptr: qa, len: qb } } },
        COptResOpt { tag: 0, inner: CResOpt { tag: 3, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } } },
        COptResOpt { tag: 9, inner: CResOpt { tag: 3, inner: CStrOpt { tag: 2, ptr: 11, len: 13 } } },
    ])
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_ep_rows_echo(xs: COptResOptList) -> COptResOptList {
    xs
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_sym_make(which: i64) -> COptResOpt {
    if which == 0 {
        let (ptr, len) = own_bytes(b"ab");
        return COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 0, ptr, len } } };
    }
    if which == 1 {
        return COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } } };
    }
    if which == 2 {
        let (ptr, len) = own_bytes(b"cd");
        return COptResOpt { tag: 0, inner: CResOpt { tag: 4, inner: CStrOpt { tag: 0, ptr, len } } };
    }
    if which == 3 {
        return COptResOpt { tag: 0, inner: CResOpt { tag: 4, inner: CStrOpt { tag: 5, ptr: 11, len: 13 } } };
    }
    COptResOpt { tag: 9, inner: CResOpt { tag: 3, inner: CStrOpt { tag: 2, ptr: 11, len: 13 } } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_sym_echo(x: COptResOpt) -> COptResOpt {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_sym_rows_echo(xs: COptResOptList) -> COptResOptList {
    xs
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_sym_grid_echo(xs: COptResOptGrid) -> COptResOptGrid {
    let _ = &xs;
    let (pa, pb) = own_bytes(b"pq");
    let (qa, qb) = own_bytes(b"rs");
    let groups = vec![
        vec![
            COptResOpt { tag: 0, inner: CResOpt { tag: 0, inner: CStrOpt { tag: 0, ptr: pa, len: pb } } },
            COptResOpt { tag: 0, inner: CResOpt { tag: 4, inner: CStrOpt { tag: 0, ptr: qa, len: qb } } },
        ],
        Vec::new(),
    ];
    if !xs.ptr.is_null() {
        let list: Vec<COptResOptList> = unsafe {
            std::slice::from_raw_parts(xs.ptr, xs.len as usize)
        }.to_vec();
        for group in list {
            if !group.ptr.is_null() {
                unsafe { octo_free(group.ptr as *mut u8) };
            }
        }
        unsafe { octo_free(xs.ptr as *mut u8) };
    }
    make_grid(&groups)
}
"#,
    )
    .expect("write option option-str result bridge");
    let bridge = temp.path().join("libocto_optoptstrres_bridge.so");
    compile_bridge_cdylib(&bridge_source, &bridge);
    let source = temp.path().join("extern_optoptstrres.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_op_make(which: Int) -> Option[Result[Option[Str], Str]]
    def rs_op_echo(x: Option[Result[Option[Str], Str]]) -> Option[Result[Option[Str], Str]]
    def rs_op_code(x: Option[Result[Option[Str], Str]]) -> Int
    def rs_op_rows_make() -> List[Option[Result[Option[Str], Str]]]
    def rs_op_rows_echo(xs: List[Option[Result[Option[Str], Str]]]) -> List[Option[Result[Option[Str], Str]]]
    def rs_op_nested_echo(xs: List[List[Option[Result[Option[Str], Str]]]]) -> List[List[Option[Result[Option[Str], Str]]]]
    def rs_op_opt_list_echo(x: Option[List[Option[Result[Option[Str], Str]]]]) -> Option[List[Option[Result[Option[Str], Str]]]]
    def rs_ep_make(which: Int) -> Option[Result[Str, Option[Str]]]
    def rs_ep_echo(x: Option[Result[Str, Option[Str]]]) -> Option[Result[Str, Option[Str]]]
    def rs_ep_code(x: Option[Result[Str, Option[Str]]]) -> Int
    def rs_ep_rows_make() -> List[Option[Result[Str, Option[Str]]]]
    def rs_ep_rows_echo(xs: List[Option[Result[Str, Option[Str]]]]) -> List[Option[Result[Str, Option[Str]]]]
    def rs_sym_make(which: Int) -> Option[Result[Option[Str], Option[Str]]]
    def rs_sym_echo(x: Option[Result[Option[Str], Option[Str]]]) -> Option[Result[Option[Str], Option[Str]]]
    def rs_sym_rows_echo(xs: List[Option[Result[Option[Str], Option[Str]]]]) -> List[Option[Result[Option[Str], Option[Str]]]]
    def rs_sym_grid_echo(xs: List[List[Option[Result[Option[Str], Option[Str]]]]]) -> List[List[Option[Result[Option[Str], Option[Str]]]]]

def show_op(x: Option[Result[Option[Str], Str]]):
    match x:
        case Some(r):
            match r:
                case Ok(inner):
                    match inner:
                        case Some(s):
                            print("ok:some:" + s)
                        case None:
                            print("ok:none")
                case Err(s):
                    print("err:plain:" + s)
        case None:
            print("none")

def show_ep(x: Option[Result[Str, Option[Str]]]):
    match x:
        case Some(r):
            match r:
                case Ok(s):
                    print("ok:plain:" + s)
                case Err(inner):
                    match inner:
                        case Some(s):
                            print("err:some:" + s)
                        case None:
                            print("err:none")
        case None:
            print("none")

def show_sym(x: Option[Result[Option[Str], Option[Str]]]):
    match x:
        case Some(r):
            match r:
                case Ok(inner):
                    match inner:
                        case Some(s):
                            print("ok:some:" + s)
                        case None:
                            print("ok:none")
                case Err(inner):
                    match inner:
                        case Some(s):
                            print("err:some:" + s)
                        case None:
                            print("err:none")
        case None:
            print("none")

def show_op_rows(rows: List[Option[Result[Option[Str], Str]]]):
    for i in 0..len(rows):
        r: Option[Result[Option[Str], Str]] = rows[i].clone()
        show_op(r)

def show_ep_rows(rows: List[Option[Result[Str, Option[Str]]]]):
    for i in 0..len(rows):
        r: Option[Result[Str, Option[Str]]] = rows[i].clone()
        show_ep(r)

def show_sym_rows(rows: List[Option[Result[Option[Str], Option[Str]]]]):
    for i in 0..len(rows):
        r: Option[Result[Option[Str], Option[Str]]] = rows[i].clone()
        show_sym(r)

def show_sym_grid(grid: List[List[Option[Result[Option[Str], Option[Str]]]]]):
    for i in 0..len(grid):
        rows: List[Option[Result[Option[Str], Option[Str]]]] = grid[i].clone()
        show_sym_rows(rows)

def main():
    for k in 0..4:
        show_op(rs_op_make(k))
        show_op(rs_op_make(k))
    show_op(Some(Ok(Some("a" + "b"))))
    show_op(Some(Ok(None)))
    show_op(Some(Err("c" + "d")))
    show_op(None)
    show_op(rs_op_echo(Some(Ok(Some("x")))))
    show_op(rs_op_echo(Some(Ok(None))))
    show_op(rs_op_echo(Some(Err("y"))))
    show_op(rs_op_echo(None))
    print(rs_op_code(Some(Ok(Some("abcd")))))
    print(rs_op_code(Some(Ok(None))))
    print(rs_op_code(Some(Err("hello"))))
    print(rs_op_code(None))
    made: List[Option[Result[Option[Str], Str]]] = rs_op_rows_make()
    show_op_rows(made)
    rows: List[Option[Result[Option[Str], Str]]] = [Some(Ok(Some("a" + "b"))), Some(Ok(None)), Some(Err("c" + "d")), None]
    echoed: List[Option[Result[Option[Str], Str]]] = rs_op_rows_echo(rows)
    show_op_rows(echoed)
    grid: List[List[Option[Result[Option[Str], Str]]]] = [[Some(Ok(Some("pq"))), Some(Err("rs"))], [Some(Ok(None)), None]]
    ng: List[List[Option[Result[Option[Str], Str]]]] = rs_op_nested_echo(grid)
    for i in 0..len(ng):
        part: List[Option[Result[Option[Str], Str]]] = ng[i].clone()
        show_op_rows(part)
    ol: Option[List[Option[Result[Option[Str], Str]]]] = rs_op_opt_list_echo(Some([Some(Ok(Some("xy"))), Some(Err("zw"))]))
    match ol:
        case Some(opt_rows):
            print("some")
            show_op_rows(opt_rows)
        case None:
            print("none")
    ol2: Option[List[Option[Result[Option[Str], Str]]]] = rs_op_opt_list_echo(None)
    match ol2:
        case Some(opt_rows):
            print("some")
            show_op_rows(opt_rows)
        case None:
            print("none")

    for k in 0..4:
        show_ep(rs_ep_make(k))
        show_ep(rs_ep_make(k))
    show_ep(Some(Ok("a" + "b")))
    show_ep(Some(Err(Some("c" + "d"))))
    show_ep(Some(Err(None)))
    show_ep(None)
    show_ep(rs_ep_echo(Some(Ok("x"))))
    show_ep(rs_ep_echo(Some(Err(Some("y")))))
    show_ep(rs_ep_echo(Some(Err(None))))
    show_ep(rs_ep_echo(None))
    print(rs_ep_code(Some(Ok("abcd"))))
    print(rs_ep_code(Some(Err(Some("hello")))))
    print(rs_ep_code(Some(Err(None))))
    print(rs_ep_code(None))
    emade: List[Option[Result[Str, Option[Str]]]] = rs_ep_rows_make()
    show_ep_rows(emade)
    erows: List[Option[Result[Str, Option[Str]]]] = [Some(Ok("a" + "b")), Some(Err(Some("c" + "d"))), Some(Err(None)), None]
    eechoed: List[Option[Result[Str, Option[Str]]]] = rs_ep_rows_echo(erows)
    show_ep_rows(eechoed)

    for k in 0..5:
        show_sym(rs_sym_make(k))
        show_sym(rs_sym_make(k))
    show_sym(rs_sym_echo(Some(Ok(Some("x")))))
    show_sym(rs_sym_echo(Some(Ok(None))))
    show_sym(rs_sym_echo(Some(Err(Some("y")))))
    show_sym(rs_sym_echo(Some(Err(None))))
    show_sym(rs_sym_echo(None))
    srows: List[Option[Result[Option[Str], Option[Str]]]] = [Some(Ok(Some("pq"))), Some(Ok(None)), Some(Err(Some("rs"))), Some(Err(None)), None]
    sechoed: List[Option[Result[Option[Str], Option[Str]]]] = rs_sym_rows_echo(srows)
    show_sym_rows(sechoed)
    sgrid: List[List[Option[Result[Option[Str], Option[Str]]]]] = [[Some(Ok(Some("old")))]]
    sng: List[List[Option[Result[Option[Str], Option[Str]]]]] = rs_sym_grid_echo(sgrid)
    show_sym_grid(sng)
"#,
    )
    .expect("write extern option option-str result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = concat!(
        "ok:some:made!\n",
        "ok:some:made!\n",
        "ok:none\n",
        "ok:none\n",
        "err:plain:bad!\n",
        "err:plain:bad!\n",
        "none\n",
        "none\n",
        "ok:some:ab\n",
        "ok:none\n",
        "err:plain:cd\n",
        "none\n",
        "ok:some:x\n",
        "ok:none\n",
        "err:plain:y\n",
        "none\n",
        "4\n",
        "-1\n",
        "105\n",
        "-2\n",
        "ok:some:hi\n",
        "ok:none\n",
        "err:plain:err\n",
        "none\n",
        "ok:some:ab\n",
        "ok:none\n",
        "err:plain:cd\n",
        "none\n",
        "ok:some:pq\n",
        "err:plain:rs\n",
        "ok:none\n",
        "none\n",
        "some\n",
        "ok:some:xy\n",
        "err:plain:zw\n",
        "none\n",
        "ok:plain:made!\n",
        "ok:plain:made!\n",
        "err:some:bad!\n",
        "err:some:bad!\n",
        "err:none\n",
        "err:none\n",
        "none\n",
        "none\n",
        "ok:plain:ab\n",
        "err:some:cd\n",
        "err:none\n",
        "none\n",
        "ok:plain:x\n",
        "err:some:y\n",
        "err:none\n",
        "none\n",
        "4\n",
        "105\n",
        "-1\n",
        "-2\n",
        "ok:plain:hi\n",
        "err:some:err\n",
        "err:none\n",
        "none\n",
        "ok:plain:ab\n",
        "err:some:cd\n",
        "err:none\n",
        "none\n",
        "ok:some:ab\n",
        "ok:some:ab\n",
        "ok:none\n",
        "ok:none\n",
        "err:some:cd\n",
        "err:some:cd\n",
        "err:none\n",
        "err:none\n",
        "none\n",
        "none\n",
        "ok:some:x\n",
        "ok:none\n",
        "err:some:y\n",
        "err:none\n",
        "none\n",
        "ok:some:pq\n",
        "ok:none\n",
        "err:some:rs\n",
        "err:none\n",
        "none\n",
        "ok:some:pq\n",
        "err:some:rs\n",
    );
    assert_eq!(stdout(&owned_run), expected);
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_export_c_wide_signatures_match_llvm() {
    let temp = TempDir::new("export-wide-c-abi");
    let source = temp.path().join("wide_exports.octo");
    fs::write(
        &source,
        r#"export "C" def sum8(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int, h: Int) -> Int:
    return a + b + c + d + e + f + g + h

export "C" def bool8(a: Bool, b: Bool, c: Bool, d: Bool, e: Bool, f: Bool, g: Bool, h: Bool) -> Int:
    total: Int = 0
    if a:
        total += 1
    if b:
        total += 1
    if c:
        total += 1
    if d:
        total += 1
    if e:
        total += 1
    if f:
        total += 10
    if h:
        total += 100
    if g:
        total += 1000
    return total

export "C" def mix_spill(a: Int, b: Int, c: Int, d: Int, e: Int, s: Str, f: Int) -> Int:
    return a + b + c + d + e + f + len(s)

export "C" def mem_stack(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, o: Option[Str], z: Int) -> Int:
    match o:
        case Some(s):
            return a + b + c + d + e + f + len(s) + z
        case None:
            return z - 1

export "C" def sret_many(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) -> Option[Str]:
    if a + b + c + d + e + f == 21:
        return Some("v" + "!")
    return None
"#,
    )
    .expect("write wide C export fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libwideabiowned.a");
    let llvm_archive = temp.path().join("libwideabillvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "wide C export build failed ({backend:?}): {}",
            stderr(&build)
        );
    }
    let _runtime = host_runtime(&temp);
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct OctoStr { ptr: *mut u8, len: usize }

#[repr(C)]
#[derive(Clone, Copy)]
struct OctoOptionStr { tag: i64, value: OctoStr }

unsafe extern "C" {
    fn sum8(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64) -> i64;
    fn bool8(a: bool, b: bool, c: bool, d: bool, e: bool, f: bool, g: bool, h: bool) -> i64;
    fn mix_spill(a: i64, b: i64, c: i64, d: i64, e: i64, s: OctoStr, f: i64) -> i64;
    fn mem_stack(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, o: OctoOptionStr, z: i64) -> i64;
    fn sret_many(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64) -> OctoOptionStr;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}

fn s(text: &str) -> OctoStr {
    OctoStr { ptr: text.as_ptr() as *mut u8, len: text.len() }
}

fn owned_str(text: &str) -> OctoStr {
    let ptr = unsafe { octo_alloc(text.len() as i64) };
    if !text.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), ptr, text.len()) };
    }
    OctoStr { ptr, len: text.len() }
}

fn main() {
    unsafe {
        println!("sum8={}", sum8(1, 2, 3, 4, 5, 6, 7, 8));
        println!("bool8={}", bool8(true, false, true, false, true, true, false, true));
        println!("mix={}", mix_spill(1, 2, 3, 4, 5, s("abc"), 6));
        // `Option[Str]` C-ABI parameters transfer buffer ownership to octo.
        let some = OctoOptionStr { tag: 0, value: owned_str("xy") };
        println!("mem={}", mem_stack(1, 2, 3, 4, 5, 6, some, 9));
        let none = OctoOptionStr { tag: 1, value: OctoStr { ptr: std::ptr::null_mut(), len: 0 } };
        println!("mem_none={}", mem_stack(1, 2, 3, 4, 5, 6, none, 4));
        let ret = sret_many(1, 2, 3, 4, 5, 6);
        println!("sret={}:{}", ret.tag, ret.value.len);
        if ret.tag == 0 && ret.value.len > 0 {
            octo_free(ret.value.ptr);
        }
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write wide C export host");
    let owned_host = compile_host_exe(
        &host_source,
        &temp,
        "static=wideabiowned",
        "wide-host-owned",
    );
    let llvm_host = compile_host_exe(&host_source, &temp, "static=wideabillvm", "wide-host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned host failed: {}",
        stderr(&owned_ran)
    );
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm host failed: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "host output mismatch"
    );
    let expected = "sum8=36\nbool8=113\nmix=24\nmem=32\nmem_none=3\nsret=0:2\n";
    assert_eq!(stdout(&owned_ran), expected);
}

#[test]
fn owned_extern_c_wide_signatures_match_llvm() {
    let temp = TempDir::new("extern-wide-c-abi");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoStr { pub ptr: *mut u8, pub len: usize }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OctoOptionStr { pub tag: i64, pub value: OctoStr }

unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
}

fn owned(text: &str) -> OctoStr {
    let ptr = unsafe { octo_alloc(text.len() as i64) };
    unsafe { std::ptr::copy_nonoverlapping(text.as_ptr(), ptr, text.len()) };
    OctoStr { ptr, len: text.len() }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_sum8(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, g: i64, h: i64) -> i64 {
    a + b + c + d + e + f + g + h
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_bool8(a: bool, b: bool, c: bool, d: bool, e: bool, f: bool, g: bool, h: bool) -> i64 {
    let mut total = 0;
    if a { total += 1; }
    if b { total += 1; }
    if c { total += 1; }
    if d { total += 1; }
    if e { total += 1; }
    if f { total += 10; }
    if h { total += 100; }
    if g { total += 1000; }
    total
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_mix_spill(a: i64, b: i64, c: i64, d: i64, e: i64, s: OctoStr, f: i64) -> i64 {
    a + b + c + d + e + f + s.len as i64
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_mem_stack(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64, o: OctoOptionStr, z: i64) -> i64 {
    if o.tag == 0 {
        let len = o.value.len as i64;
        unsafe { octo_free(o.value.ptr) };
        a + b + c + d + e + f + len + z
    } else {
        z - 1
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_sret_many(a: i64, b: i64, c: i64, d: i64, e: i64, f: i64) -> OctoOptionStr {
    if a + b + c + d + e + f == 21 {
        OctoOptionStr { tag: 0, value: owned("ok") }
    } else {
        OctoOptionStr { tag: 1, value: OctoStr { ptr: std::ptr::null_mut(), len: 0 } }
    }
}
"#,
    )
    .expect("write wide C bridge");
    let bridge = temp.path().join("libwide_bridge.so");
    compile_bridge_cdylib(&bridge_source, &bridge);

    let source = temp.path().join("wide_externs.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_sum8(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int, h: Int) -> Int
    def rs_bool8(a: Bool, b: Bool, c: Bool, d: Bool, e: Bool, f: Bool, g: Bool, h: Bool) -> Int
    def rs_mix_spill(a: Int, b: Int, c: Int, d: Int, e: Int, s: Str, f: Int) -> Int
    def rs_mem_stack(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, o: Option[Str], z: Int) -> Int
    def rs_sret_many(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int) -> Option[Str]

def main():
    print(rs_sum8(1, 2, 3, 4, 5, 6, 7, 8))
    print(rs_bool8(True, False, True, False, True, True, False, True))
    print(rs_mix_spill(1, 2, 3, 4, 5, "abc", 6))
    o: Option[Str] = Some("xy")
    print(rs_mem_stack(1, 2, 3, 4, 5, 6, o, 9))
    none: Option[Str] = None
    print(rs_mem_stack(1, 2, 3, 4, 5, 6, none, 4))
    r = rs_sret_many(1, 2, 3, 4, 5, 6)
    match r:
        case Some(s):
            print(s)
        case None:
            print("none")
    bad = rs_sret_many(1, 1, 1, 1, 1, 1)
    match bad:
        case Some(s):
            print("bad")
        case None:
            print("none")
"#,
    )
    .expect("write wide C extern fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "owned stderr: {} / llvm stderr: {}",
        stderr(&owned_run),
        stderr(&llvm_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "36\n113\n24\n32\n3\nok\nnone\n";
    assert_eq!(stdout(&llvm_run), expected);
}
#[test]
fn owned_library_exports_wide_scalar_structs_and_lists() {
    let temp = TempDir::new("library-wide-scalar-structs");
    let source = temp.path().join("owned_wide_scalar_structs.octo");
    fs::write(
        &source,
        r#"struct Triple:
    a: Int
    b: Bool
    c: Int

struct Quad:
    a: Int
    b: Bool
    c: Int
    d: Bool

struct Penta:
    a: Int
    b: Bool
    c: Int
    d: Bool
    e: Int

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

export "C" def echo_triple(t: Triple) -> Triple:
    return t

export "C" def make_triple() -> Triple:
    return Triple(7, True, -3)

export "C" def count_triple(t: Triple) -> Int:
    return t.a + bit(t.b) + t.c

export "C" def make_quad() -> Quad:
    return Quad(11, True, -4, False)

export "C" def count_quad(q: Quad) -> Int:
    return q.a + bit(q.b) + q.c + bit(q.d)

export "C" def count_penta(p: Penta) -> Int:
    return p.a + bit(p.b) + p.c + bit(p.d) + p.e

export "C" def echo_quads(xs: List[Quad]) -> List[Quad]:
    return xs

export "C" def make_triples() -> List[Triple]:
    return [Triple(1, True, 2), Triple(-4, False, 5)]
"#,
    )
    .expect("write wide scalar struct library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libwidestructown.a");
    let llvm_archive = temp.path().join("libwidestructllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CTriple { a: i64, b: i64, c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CQuad { a: i64, b: i64, c: i64, d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CPenta { a: i64, b: i64, c: i64, d: i64, e: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_triple(t: CTriple) -> CTriple;
    fn make_triple() -> CTriple;
    fn count_triple(t: CTriple) -> i64;
    fn make_quad() -> CQuad;
    fn count_quad(q: CQuad) -> i64;
    fn count_penta(p: CPenta) -> i64;
    fn echo_quads(xs: CList) -> CList;
    fn make_triples() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn take_rows<T: Copy>(list: CList) -> Vec<T> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const T, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn main() {
    unsafe {
        let t = echo_triple(CTriple { a: 5, b: 9, c: -2 });
        println!("echo_triple={},{},{}", t.a, t.b, t.c);
        let t = make_triple();
        println!("make_triple={},{},{}", t.a, t.b, t.c);
        println!("count_triple={}", count_triple(CTriple { a: 5, b: 7, c: 3 }));
        let q = make_quad();
        println!("make_quad={},{},{},{}", q.a, q.b, q.c, q.d);
        println!("count_quad={}", count_quad(CQuad { a: 2, b: 0, c: 5, d: -9 }));
        println!("count_penta={}", count_penta(CPenta { a: 1, b: 4, c: 2, d: 0, e: 3 }));
        let ptr = octo_alloc(2 * std::mem::size_of::<CQuad>() as i64);
        (ptr as *mut CQuad).write(CQuad { a: 1, b: 0, c: 2, d: 1 });
        (ptr.add(std::mem::size_of::<CQuad>()) as *mut CQuad)
            .write(CQuad { a: 3, b: 5, c: 4, d: 0 });
        let xs = echo_quads(CList { ptr, len: 2 });
        let out = take_rows::<CQuad>(xs);
        println!(
            "echo_quads={}:{}",
            out.len(),
            out.iter()
                .map(|r| format!("{},{},{},{}", r.a, r.b, r.c, r.d))
                .collect::<Vec<_>>()
                .join(";")
        );
        let ts = take_rows::<CTriple>(make_triples());
        println!(
            "make_triples={}:{}",
            ts.len(),
            ts.iter()
                .map(|r| format!("{},{},{}", r.a, r.b, r.c))
                .collect::<Vec<_>>()
                .join(";")
        );
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write wide scalar struct host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=widestructown", "host-owned");
    let llvm_host = compile_host("static=widestructllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_triple=5,1,-2\nmake_triple=7,1,-3\ncount_triple=9\nmake_quad=11,1,-4,0\ncount_quad=8\ncount_penta=7\necho_quads=2:1,0,2,1;3,1,4,0\nmake_triples=2:1,1,2;-4,0,5\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_wide_scalar_structs_and_lists_match_llvm() {
    let temp = TempDir::new("extern-wide-scalar-structs");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTriple { pub a: i64, pub b: i64, pub c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CQuad { pub a: i64, pub b: i64, pub c: i64, pub d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPenta { pub a: i64, pub b: i64, pub c: i64, pub d: i64, pub e: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_triple_next(t: CTriple) -> CTriple {
    CTriple { a: t.a + 1, b: if t.b != 0 { 0 } else { 5 }, c: t.c - 1 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_triple_make() -> CTriple {
    CTriple { a: 4, b: 9, c: -2 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_quad_sum(q: CQuad) -> i64 {
    q.a + q.b + q.c * 2 + q.d
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_quad_make() -> CQuad {
    CQuad { a: 1, b: 3, c: -2, d: 4 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_penta_make() -> CPenta {
    CPenta { a: 5, b: 0, c: 2, d: 7, e: -1 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_quad_list_echo(xs: CList) -> CList {
    xs
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_quad_list_make() -> CList {
    let rows = [
        CQuad { a: 2, b: 0, c: 1, d: 3 },
        CQuad { a: -1, b: 4, c: 5, d: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CQuad>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * std::mem::size_of::<CQuad>()) as *mut CQuad).write(*row)
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
"#,
    )
    .expect("write wide scalar struct bridge");
    let bridge = temp.path().join("libocto_wide_scalar_struct_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_wide_scalar_structs.octo");
    fs::write(
        &source,
        r#"struct Triple:
    a: Int
    b: Bool
    c: Int

struct Quad:
    a: Int
    b: Bool
    c: Int
    d: Bool

struct Penta:
    a: Int
    b: Bool
    c: Int
    d: Bool
    e: Int

extern "C":
    def rs_triple_next(t: Triple) -> Triple
    def rs_triple_make() -> Triple
    def rs_quad_sum(q: Quad) -> Int
    def rs_quad_make() -> Quad
    def rs_penta_make() -> Penta
    def rs_quad_list_echo(xs: List[Quad]) -> List[Quad]
    def rs_quad_list_make() -> List[Quad]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def main():
    t: Triple = rs_triple_next(Triple(1, True, 9))
    print(t.a)
    print(bit(t.b))
    print(t.c)
    t2: Triple = rs_triple_make()
    print(t2.a)
    print(bit(t2.b))
    print(t2.c)
    print(rs_quad_sum(Quad(1, True, 3, False)))
    q: Quad = rs_quad_make()
    print(q.a)
    print(bit(q.b))
    print(q.c)
    print(bit(q.d))
    p: Penta = rs_penta_make()
    print(p.a + bit(p.b) + p.c + bit(p.d) + p.e)
    xs: List[Quad] = [Quad(1, False, 2, True), Quad(3, True, 4, False)]
    ys: List[Quad] = rs_quad_list_echo(xs)
    print(len(ys))
    for i in 0..len(ys):
        print(ys[i].a)
        print(bit(ys[i].b))
        print(ys[i].c)
        print(bit(ys[i].d))
    zs: List[Quad] = rs_quad_list_make()
    print(len(zs))
    for i in 0..len(zs):
        print(zs[i].a)
        print(bit(zs[i].b))
        print(zs[i].c)
        print(bit(zs[i].d))
"#,
    )
    .expect("write extern wide scalar struct fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "2\n0\n8\n4\n1\n-2\n8\n1\n1\n-2\n1\n7\n2\n1\n0\n2\n1\n3\n1\n4\n0\n2\n2\n0\n1\n1\n-1\n1\n5\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_wide_scalar_tuples_and_lists() {
    let temp = TempDir::new("library-wide-scalar-tuples");
    let source = temp.path().join("owned_wide_scalar_tuples.octo");
    fs::write(
        &source,
        r#"def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

export "C" def echo_triple(t: (Int, Bool, Int)) -> (Int, Bool, Int):
    return t

export "C" def make_triple() -> (Int, Bool, Int):
    return (7, True, -3)

export "C" def count_triple(t: (Int, Bool, Int)) -> Int:
    return t.0 + bit(t.1) + t.2

export "C" def make_quad() -> (Int, Bool, Int, Bool):
    return (11, True, -4, False)

export "C" def count_quad(q: (Int, Bool, Int, Bool)) -> Int:
    return q.0 + bit(q.1) + q.2 + bit(q.3)

export "C" def count_penta(p: (Int, Bool, Int, Bool, Int)) -> Int:
    return p.0 + bit(p.1) + p.2 + bit(p.3) + p.4

export "C" def echo_quads(xs: List[(Int, Bool, Int, Bool)]) -> List[(Int, Bool, Int, Bool)]:
    return xs

export "C" def make_triples() -> List[(Int, Bool, Int)]:
    return [(1, True, 2), (-4, False, 5)]
"#,
    )
    .expect("write wide scalar tuple library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libwidetupleown.a");
    let llvm_archive = temp.path().join("libwidetuplellvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CTriple { a: i64, b: i64, c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CQuad { a: i64, b: i64, c: i64, d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CPenta { a: i64, b: i64, c: i64, d: i64, e: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_triple(t: CTriple) -> CTriple;
    fn make_triple() -> CTriple;
    fn count_triple(t: CTriple) -> i64;
    fn make_quad() -> CQuad;
    fn count_quad(q: CQuad) -> i64;
    fn count_penta(p: CPenta) -> i64;
    fn echo_quads(xs: CList) -> CList;
    fn make_triples() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn take_rows<T: Copy>(list: CList) -> Vec<T> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const T, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn main() {
    unsafe {
        let t = echo_triple(CTriple { a: 5, b: 9, c: -2 });
        println!("echo_triple={},{},{}", t.a, t.b, t.c);
        let t = make_triple();
        println!("make_triple={},{},{}", t.a, t.b, t.c);
        println!("count_triple={}", count_triple(CTriple { a: 5, b: 7, c: 3 }));
        let q = make_quad();
        println!("make_quad={},{},{},{}", q.a, q.b, q.c, q.d);
        println!("count_quad={}", count_quad(CQuad { a: 2, b: 0, c: 5, d: -9 }));
        println!("count_penta={}", count_penta(CPenta { a: 1, b: 4, c: 2, d: 0, e: 3 }));
        let ptr = octo_alloc(2 * std::mem::size_of::<CQuad>() as i64);
        (ptr as *mut CQuad).write(CQuad { a: 1, b: 0, c: 2, d: 1 });
        (ptr.add(std::mem::size_of::<CQuad>()) as *mut CQuad)
            .write(CQuad { a: 3, b: 5, c: 4, d: 0 });
        let xs = echo_quads(CList { ptr, len: 2 });
        let out = take_rows::<CQuad>(xs);
        println!(
            "echo_quads={}:{}",
            out.len(),
            out.iter()
                .map(|r| format!("{},{},{},{}", r.a, r.b, r.c, r.d))
                .collect::<Vec<_>>()
                .join(";")
        );
        let ts = take_rows::<CTriple>(make_triples());
        println!(
            "make_triples={}:{}",
            ts.len(),
            ts.iter()
                .map(|r| format!("{},{},{}", r.a, r.b, r.c))
                .collect::<Vec<_>>()
                .join(";")
        );
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write wide scalar tuple host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=widetupleown", "host-owned");
    let llvm_host = compile_host("static=widetuplellvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_triple=5,1,-2\nmake_triple=7,1,-3\ncount_triple=9\nmake_quad=11,1,-4,0\ncount_quad=8\ncount_penta=7\necho_quads=2:1,0,2,1;3,1,4,0\nmake_triples=2:1,1,2;-4,0,5\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_wide_scalar_tuples_match_llvm() {
    let temp = TempDir::new("extern-wide-scalar-tuples");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTriple { pub a: i64, pub b: i64, pub c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CQuad { pub a: i64, pub b: i64, pub c: i64, pub d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CPenta { pub a: i64, pub b: i64, pub c: i64, pub d: i64, pub e: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_triple_next(t: CTriple) -> CTriple {
    CTriple { a: t.a + 1, b: if t.b != 0 { 0 } else { 5 }, c: t.c - 1 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_triple_make() -> CTriple {
    CTriple { a: 4, b: 9, c: -2 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_quad_sum(q: CQuad) -> i64 {
    q.a + q.b + q.c * 2 + q.d
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_quad_make() -> CQuad {
    CQuad { a: 1, b: 3, c: -2, d: 4 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_penta_make() -> CPenta {
    CPenta { a: 5, b: 0, c: 2, d: 7, e: -1 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_quad_list_echo(xs: CList) -> CList {
    xs
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_quad_list_make() -> CList {
    let rows = [
        CQuad { a: 2, b: 0, c: 1, d: 3 },
        CQuad { a: -1, b: 4, c: 5, d: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CQuad>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * std::mem::size_of::<CQuad>()) as *mut CQuad).write(*row)
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
"#,
    )
    .expect("write wide scalar tuple bridge");
    let bridge = temp.path().join("libocto_wide_scalar_tuple_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_wide_scalar_tuples.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_triple_next(t: (Int, Bool, Int)) -> (Int, Bool, Int)
    def rs_triple_make() -> (Int, Bool, Int)
    def rs_quad_sum(q: (Int, Bool, Int, Bool)) -> Int
    def rs_quad_make() -> (Int, Bool, Int, Bool)
    def rs_penta_make() -> (Int, Bool, Int, Bool, Int)
    def rs_quad_list_echo(xs: List[(Int, Bool, Int, Bool)]) -> List[(Int, Bool, Int, Bool)]
    def rs_quad_list_make() -> List[(Int, Bool, Int, Bool)]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def main():
    t: (Int, Bool, Int) = rs_triple_next((1, True, 9))
    print(t.0)
    print(bit(t.1))
    print(t.2)
    t2: (Int, Bool, Int) = rs_triple_make()
    print(t2.0)
    print(bit(t2.1))
    print(t2.2)
    print(rs_quad_sum((1, True, 3, False)))
    q: (Int, Bool, Int, Bool) = rs_quad_make()
    print(q.0)
    print(bit(q.1))
    print(q.2)
    print(bit(q.3))
    p: (Int, Bool, Int, Bool, Int) = rs_penta_make()
    print(p.0 + bit(p.1) + p.2 + bit(p.3) + p.4)
    xs: List[(Int, Bool, Int, Bool)] = [(1, False, 2, True), (3, True, 4, False)]
    ys: List[(Int, Bool, Int, Bool)] = rs_quad_list_echo(xs)
    print(len(ys))
    for i in 0..len(ys):
        print(ys[i].0)
        print(bit(ys[i].1))
        print(ys[i].2)
        print(bit(ys[i].3))
    zs: List[(Int, Bool, Int, Bool)] = rs_quad_list_make()
    print(len(zs))
    for i in 0..len(zs):
        print(zs[i].0)
        print(bit(zs[i].1))
        print(zs[i].2)
        print(bit(zs[i].3))
"#,
    )
    .expect("write extern wide scalar tuple fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "2\n0\n8\n4\n1\n-2\n8\n1\n1\n-2\n1\n7\n2\n1\n0\n2\n1\n3\n1\n4\n0\n2\n2\n0\n1\n1\n-1\n1\n5\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_wide_scalar_user_enums_and_lists() {
    let temp = TempDir::new("library-wide-scalar-user-enums");
    let source = temp.path().join("owned_wide_scalar_user_enums.octo");
    fs::write(
        &source,
        r#"enum Wide:
    Empty
    Pair(Int, Bool)
    Triple(Bool, Int, Int)
    Quad(Int, Bool, Int, Bool)

enum Wide3:
    Empty
    Pair(Int, Bool)
    Triple(Bool, Int, Int)

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

export "C" def echo_wide(w: Wide) -> Wide:
    return w

export "C" def make_wide() -> Wide:
    return Wide.Quad(7, True, -3, False)

export "C" def count_wide(w: Wide) -> Int:
    match w:
        case Wide.Empty:
            return 10
        case Wide.Pair(a, b):
            return a + bit(b)
        case Wide.Triple(b, a, c):
            return bit(b) * 100 + a + c
        case Wide.Quad(a, b, c, d):
            return a + bit(b) * 10 + c + bit(d) * 100

export "C" def echo_wide3(w: Wide3) -> Wide3:
    return w

export "C" def make_wide3() -> Wide3:
    return Wide3.Triple(True, -2, 8)

export "C" def echo_wides(xs: List[Wide]) -> List[Wide]:
    return xs

export "C" def make_wides() -> List[Wide]:
    return [Wide.Empty, Wide.Pair(1, True), Wide.Triple(False, 2, 3), Wide.Quad(4, True, 5, False)]

export "C" def echo_wide3s(xs: List[Wide3]) -> List[Wide3]:
    return xs

export "C" def make_wide3s() -> List[Wide3]:
    return [Wide3.Empty, Wide3.Pair(6, False), Wide3.Triple(True, -4, 9)]
"#,
    )
    .expect("write wide scalar user enum library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libwideenumown.a");
    let llvm_archive = temp.path().join("libwideenumllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CWide { tag: i64, a: i64, b: i64, c: i64, d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CWide3 { tag: i64, a: i64, b: i64, c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_wide(w: CWide) -> CWide;
    fn make_wide() -> CWide;
    fn count_wide(w: CWide) -> i64;
    fn echo_wide3(w: CWide3) -> CWide3;
    fn make_wide3() -> CWide3;
    fn echo_wides(xs: CList) -> CList;
    fn make_wides() -> CList;
    fn echo_wide3s(xs: CList) -> CList;
    fn make_wide3s() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn take_rows<T: Copy>(list: CList) -> Vec<T> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const T, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn wide_text(w: CWide) -> String {
    format!("{},{},{},{},{}", w.tag, w.a, w.b, w.c, w.d)
}
fn wide3_text(w: CWide3) -> String {
    format!("{},{},{},{}", w.tag, w.a, w.b, w.c)
}
fn main() {
    unsafe {
        let w = echo_wide(CWide { tag: 2, a: 5, b: 9, c: -2, d: 44 });
        println!("echo_wide={}", wide_text(w));
        let w = make_wide();
        println!("make_wide={}", wide_text(w));
        println!("count_pair={}", count_wide(CWide { tag: 1, a: 3, b: 5, c: 7, d: 9 }));
        println!("count_empty={}", count_wide(CWide { tag: 0, a: 3, b: 5, c: 7, d: 9 }));
        println!("count_quad={}", count_wide(CWide { tag: 3, a: 2, b: 0, c: 5, d: -9 }));
        let w3 = echo_wide3(CWide3 { tag: 2, a: 9, b: 1, c: -4 });
        println!("echo_wide3={}", wide3_text(w3));
        let w3 = make_wide3();
        println!("make_wide3={}", wide3_text(w3));
        let ptr = octo_alloc(4 * std::mem::size_of::<CWide>() as i64);
        (ptr as *mut CWide).write(CWide { tag: 0, a: 0, b: 0, c: 0, d: 0 });
        (ptr.add(std::mem::size_of::<CWide>()) as *mut CWide)
            .write(CWide { tag: 1, a: 1, b: 5, c: 99, d: 99 });
        (ptr.add(2 * std::mem::size_of::<CWide>()) as *mut CWide)
            .write(CWide { tag: 2, a: 0, b: 2, c: 3, d: 7 });
        (ptr.add(3 * std::mem::size_of::<CWide>()) as *mut CWide)
            .write(CWide { tag: 3, a: 4, b: 5, c: -1, d: 0 });
        let xs = echo_wides(CList { ptr, len: 4 });
        let out = take_rows::<CWide>(xs);
        println!(
            "echo_wides={}:{}",
            out.len(),
            out.iter()
                .map(|r| wide_text(*r))
                .collect::<Vec<_>>()
                .join(";")
        );
        let ts = take_rows::<CWide>(make_wides());
        println!(
            "make_wides={}:{}",
            ts.len(),
            ts.iter()
                .map(|r| wide_text(*r))
                .collect::<Vec<_>>()
                .join(";")
        );
        let ptr = octo_alloc(3 * std::mem::size_of::<CWide3>() as i64);
        (ptr as *mut CWide3).write(CWide3 { tag: 0, a: 0, b: 0, c: 0 });
        (ptr.add(std::mem::size_of::<CWide3>()) as *mut CWide3)
            .write(CWide3 { tag: 1, a: 6, b: 8, c: 9 });
        (ptr.add(2 * std::mem::size_of::<CWide3>()) as *mut CWide3)
            .write(CWide3 { tag: 2, a: 5, b: -4, c: 9 });
        let xs = echo_wide3s(CList { ptr, len: 3 });
        let out = take_rows::<CWide3>(xs);
        println!(
            "echo_wide3s={}:{}",
            out.len(),
            out.iter()
                .map(|r| wide3_text(*r))
                .collect::<Vec<_>>()
                .join(";")
        );
        let ts = take_rows::<CWide3>(make_wide3s());
        println!(
            "make_wide3s={}:{}",
            ts.len(),
            ts.iter()
                .map(|r| wide3_text(*r))
                .collect::<Vec<_>>()
                .join(";")
        );
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write wide scalar user enum host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=wideenumown", "host-owned");
    let llvm_host = compile_host("static=wideenumllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_wide=2,1,9,-2,0\nmake_wide=3,7,1,-3,0\ncount_pair=4\ncount_empty=10\ncount_quad=107\necho_wide3=2,1,1,-4\nmake_wide3=2,1,-2,8\necho_wides=4:0,0,0,0,0;1,1,1,0,0;2,0,2,3,0;3,4,1,-1,0\nmake_wides=4:0,0,0,0,0;1,1,1,0,0;2,0,2,3,0;3,4,1,5,0\necho_wide3s=3:0,0,0,0;1,6,1,0;2,1,-4,9\nmake_wide3s=3:0,0,0,0;1,6,0,0;2,1,-4,9\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_wide_scalar_user_enums_match_llvm() {
    let temp = TempDir::new("extern-wide-scalar-user-enums");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWide { pub tag: i64, pub a: i64, pub b: i64, pub c: i64, pub d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_wide_make() -> CWide {
    CWide { tag: 2, a: 7, b: 9, c: -4, d: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_wide_quad() -> CWide {
    CWide { tag: 3, a: 11, b: 0, c: -5, d: 6 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_wide_next(w: CWide) -> CWide {
    if w.tag == 1 {
        return CWide {
            tag: 2,
            a: if w.b != 0 { 1 } else { 0 },
            b: w.a + 1,
            c: 5,
            d: 0,
        };
    }
    if w.tag == 2 {
        return CWide {
            tag: 3,
            a: w.b + 1,
            b: w.c,
            c: w.a - 1,
            d: 0,
        };
    }
    CWide { tag: 0, a: 0, b: 0, c: 0, d: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_wide_sum(w: CWide) -> i64 {
    w.tag * 1000 + w.a * 100 + w.b * 10 + w.c + w.d
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_wide_bad() -> CWide {
    CWide { tag: 9, a: 1, b: 2, c: 3, d: 4 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_wide_list_echo(xs: CList) -> CList {
    xs
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_wide_list_make() -> CList {
    let rows = [
        CWide { tag: 0, a: 0, b: 0, c: 0, d: 0 },
        CWide { tag: 1, a: 5, b: 8, c: 9, d: 9 },
        CWide { tag: 2, a: 0, b: 6, c: -2, d: 7 },
        CWide { tag: 3, a: 4, b: 2, c: -1, d: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CWide>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * std::mem::size_of::<CWide>()) as *mut CWide).write(*row)
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
"#,
    )
    .expect("write wide scalar user enum bridge");
    let bridge = temp.path().join("libocto_wide_scalar_user_enum_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_wide_scalar_user_enums.octo");
    fs::write(
        &source,
        r#"enum Wide:
    Empty
    Pair(Int, Bool)
    Triple(Bool, Int, Int)
    Quad(Int, Bool, Int, Bool)

extern "C":
    def rs_wide_make() -> Wide
    def rs_wide_quad() -> Wide
    def rs_wide_next(w: Wide) -> Wide
    def rs_wide_sum(w: Wide) -> Int
    def rs_wide_bad() -> Wide
    def rs_wide_list_echo(xs: List[Wide]) -> List[Wide]
    def rs_wide_list_make() -> List[Wide]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def show(w: Wide):
    match w:
        case Wide.Empty:
            print(0)
        case Wide.Pair(a, b):
            print(a)
            print(bit(b))
        case Wide.Triple(b, a, c):
            print(bit(b))
            print(a)
            print(c)
        case Wide.Quad(a, b, c, d):
            print(a)
            print(bit(b))
            print(c)
            print(bit(d))

def main():
    w: Wide = rs_wide_make()
    show(w)
    q: Wide = rs_wide_quad()
    show(q)
    n: Wide = rs_wide_next(Wide.Pair(1, True))
    show(n)
    m: Wide = rs_wide_next(n)
    show(m)
    print(rs_wide_sum(Wide.Pair(5, True)))
    print(rs_wide_sum(Wide.Triple(True, 2, 3)))
    b: Wide = rs_wide_bad()
    show(b)
    xs: List[Wide] = [Wide.Empty, Wide.Pair(1, True), Wide.Triple(False, 2, 3), Wide.Quad(4, True, 5, False)]
    ys: List[Wide] = rs_wide_list_echo(xs)
    print(len(ys))
    for i in 0..len(ys):
        show(ys[i])
    zs: List[Wide] = rs_wide_list_make()
    print(len(zs))
    for i in 0..len(zs):
        show(zs[i])
"#,
    )
    .expect("write extern wide scalar user enum fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "1\n9\n-4\n11\n0\n-5\n1\n1\n2\n5\n3\n1\n0\n0\n1510\n2123\n1\n1\n3\n1\n4\n0\n1\n1\n0\n2\n3\n4\n1\n5\n0\n4\n0\n5\n1\n0\n6\n-2\n4\n1\n-1\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_wide_scalar_user_enum_option_results_and_lists() {
    let temp = TempDir::new("library-wide-scalar-user-enum-option-results");
    let source = temp
        .path()
        .join("owned_wide_scalar_user_enum_option_results.octo");
    fs::write(
        &source,
        r#"enum Wide:
    Empty
    Pair(Int, Bool)
    Triple(Bool, Int, Int)
    Quad(Int, Bool, Int, Bool)

enum Wide3:
    Empty
    Pair(Int, Bool)
    Triple(Bool, Int, Int)

export "C" def echo_opt(x: Option[Wide]) -> Option[Wide]:
    return x

export "C" def make_opt() -> Option[Wide]:
    return Some(Wide.Quad(7, True, -3, False))

export "C" def make_none() -> Option[Wide]:
    none_opt: Option[Wide] = None
    return none_opt

export "C" def echo_res(x: Result[Wide, Wide3]) -> Result[Wide, Wide3]:
    return x

export "C" def make_res_ok() -> Result[Wide, Wide3]:
    return Ok(Wide.Triple(True, -2, 8))

export "C" def make_res_err() -> Result[Wide, Wide3]:
    return Err(Wide3.Triple(True, -4, 9))

export "C" def echo_opt_rows(xs: List[Option[Wide]]) -> List[Option[Wide]]:
    return xs

export "C" def make_opt_rows() -> List[Option[Wide]]:
    return [Some(Wide.Pair(1, True)), None, Some(Wide.Quad(4, True, 5, False))]

export "C" def echo_res_rows(xs: List[Result[Wide, Wide3]]) -> List[Result[Wide, Wide3]]:
    return xs

export "C" def make_res_rows() -> List[Result[Wide, Wide3]]:
    return [Ok(Wide.Quad(2, False, -3, True)), Err(Wide3.Pair(7, True)), Err(Wide3.Triple(False, 8, 9))]
"#,
    )
    .expect("write wide scalar user enum option/result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libwideenumoptown.a");
    let llvm_archive = temp.path().join("libwideenumoptllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CWide { tag: i64, a: i64, b: i64, c: i64, d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct COptWide { outer: i64, w: CWide }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResWide { outer: i64, w: CWide }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_opt(x: COptWide) -> COptWide;
    fn make_opt() -> COptWide;
    fn make_none() -> COptWide;
    fn echo_res(x: CResWide) -> CResWide;
    fn make_res_ok() -> CResWide;
    fn make_res_err() -> CResWide;
    fn echo_opt_rows(xs: CList) -> CList;
    fn make_opt_rows() -> CList;
    fn echo_res_rows(xs: CList) -> CList;
    fn make_res_rows() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn take_rows<T: Copy>(list: CList) -> Vec<T> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const T, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn opt_text(o: COptWide) -> String {
    format!("{},{},{},{},{},{}", o.outer, o.w.tag, o.w.a, o.w.b, o.w.c, o.w.d)
}
fn res_text(r: CResWide) -> String {
    format!("{},{},{},{},{},{}", r.outer, r.w.tag, r.w.a, r.w.b, r.w.c, r.w.d)
}
fn rows_text<T: Copy>(rows: &[T], render: fn(T) -> String) -> String {
    format!(
        "{}:{}",
        rows.len(),
        rows.iter().map(|r| render(*r)).collect::<Vec<_>>().join(";")
    )
}
fn main() {
    unsafe {
        let o = echo_opt(COptWide { outer: 0, w: CWide { tag: 2, a: 9, b: -2, c: 4, d: 77 } });
        println!("echo_opt_triple={}", opt_text(o));
        let o = echo_opt(COptWide { outer: 7, w: CWide { tag: 1, a: 5, b: 1, c: 2, d: 3 } });
        println!("echo_opt_none={}", opt_text(o));
        let o = echo_opt(COptWide { outer: 0, w: CWide { tag: 9, a: 2, b: 0, c: -5, d: 3 } });
        println!("echo_opt_bad_inner={}", opt_text(o));
        println!("make_opt={}", opt_text(make_opt()));
        println!("make_none={}", opt_text(make_none()));
        let r = echo_res(CResWide { outer: 0, w: CWide { tag: 3, a: 2, b: 0, c: -3, d: 1 } });
        println!("echo_res_ok={}", res_text(r));
        let r = echo_res(CResWide { outer: 2, w: CWide { tag: 2, a: 5, b: -7, c: 8, d: 99 } });
        println!("echo_res_err={}", res_text(r));
        let r = echo_res(CResWide { outer: 0, w: CWide { tag: 9, a: 0, b: 4, c: -2, d: 7 } });
        println!("echo_res_bad_inner={}", res_text(r));
        println!("make_res_ok={}", res_text(make_res_ok()));
        println!("make_res_err={}", res_text(make_res_err()));
        let ptr = octo_alloc(3 * std::mem::size_of::<COptWide>() as i64);
        (ptr as *mut COptWide).write(COptWide {
            outer: 0,
            w: CWide { tag: 1, a: 1, b: 1, c: 99, d: 99 },
        });
        (ptr.add(std::mem::size_of::<COptWide>()) as *mut COptWide).write(COptWide {
            outer: 1,
            w: CWide { tag: 2, a: 3, b: 4, c: 5, d: 6 },
        });
        (ptr.add(2 * std::mem::size_of::<COptWide>()) as *mut COptWide).write(COptWide {
            outer: 0,
            w: CWide { tag: 9, a: 4, b: 0, c: -5, d: 2 },
        });
        let xs = echo_opt_rows(CList { ptr, len: 3 });
        let out = take_rows::<COptWide>(xs);
        println!("echo_opt_rows={}", rows_text(&out, opt_text));
        let out = take_rows::<COptWide>(make_opt_rows());
        println!("make_opt_rows={}", rows_text(&out, opt_text));
        let ptr = octo_alloc(2 * std::mem::size_of::<CResWide>() as i64);
        (ptr as *mut CResWide).write(CResWide {
            outer: 0,
            w: CWide { tag: 2, a: 0, b: 6, c: 7, d: 8 },
        });
        (ptr.add(std::mem::size_of::<CResWide>()) as *mut CResWide).write(CResWide {
            outer: 5,
            w: CWide { tag: 2, a: 9, b: 1, c: -3, d: 4 },
        });
        let xs = echo_res_rows(CList { ptr, len: 2 });
        let out = take_rows::<CResWide>(xs);
        println!("echo_res_rows={}", rows_text(&out, res_text));
        let out = take_rows::<CResWide>(make_res_rows());
        println!("make_res_rows={}", rows_text(&out, res_text));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write wide scalar user enum option/result host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=wideenumoptown", "host-owned");
    let llvm_host = compile_host("static=wideenumoptllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_opt_triple=0,2,1,-2,4,0\necho_opt_none=1,0,0,0,0,0\necho_opt_bad_inner=0,3,2,0,-5,1\nmake_opt=0,3,7,1,-3,0\nmake_none=1,0,0,0,0,0\necho_res_ok=0,3,2,0,-3,1\necho_res_err=1,2,1,-7,8,0\necho_res_bad_inner=0,3,0,1,-2,1\nmake_res_ok=0,2,1,-2,8,0\nmake_res_err=1,2,1,-4,9,0\necho_opt_rows=3:0,1,1,1,0,0;1,0,0,0,0,0;0,3,4,0,-5,1\nmake_opt_rows=3:0,1,1,1,0,0;1,0,0,0,0,0;0,3,4,1,5,0\necho_res_rows=2:0,2,0,6,7,0;1,2,1,1,-3,0\nmake_res_rows=3:0,3,2,0,-3,1;1,1,7,1,0,0;1,2,0,8,9,0\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_wide_scalar_user_enums_option_results_match_llvm() {
    let temp = TempDir::new("extern-wide-scalar-user-enum-option-results");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWide { pub tag: i64, pub a: i64, pub b: i64, pub c: i64, pub d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptWide { pub outer: i64, pub w: CWide }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CResWide { pub outer: i64, pub w: CWide }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_make() -> COptWide {
    COptWide { outer: 0, w: CWide { tag: 1, a: 3, b: 1, c: 0, d: 0 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_none() -> COptWide {
    COptWide { outer: 1, w: CWide { tag: 0, a: 0, b: 0, c: 0, d: 0 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_bad_outer() -> COptWide {
    COptWide { outer: 7, w: CWide { tag: 2, a: 5, b: 1, c: 2, d: 3 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_echo(x: COptWide) -> COptWide {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_make_ok() -> CResWide {
    CResWide { outer: 0, w: CWide { tag: 3, a: 7, b: 1, c: -3, d: 0 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_make_err() -> CResWide {
    CResWide { outer: 1, w: CWide { tag: 2, a: 1, b: -4, c: 9, d: 0 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_bad_outer() -> CResWide {
    CResWide { outer: 9, w: CWide { tag: 1, a: 5, b: 1, c: 2, d: 3 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_bad_inner() -> CResWide {
    CResWide { outer: 0, w: CWide { tag: 9, a: 2, b: 0, c: -5, d: 3 } }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_echo(x: CResWide) -> CResWide {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows_echo(xs: CList) -> CList {
    xs
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_rows_echo(xs: CList) -> CList {
    xs
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows_make() -> CList {
    let rows = [
        COptWide { outer: 0, w: CWide { tag: 1, a: 2, b: 9, c: 7, d: 5 } },
        COptWide { outer: 4, w: CWide { tag: 2, a: 1, b: 2, c: 3, d: 4 } },
        COptWide { outer: 0, w: CWide { tag: 8, a: 6, b: 1, c: -2, d: 0 } },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<COptWide>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * std::mem::size_of::<COptWide>()) as *mut COptWide).write(*row)
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_rows_make() -> CList {
    let rows = [
        CResWide { outer: 0, w: CWide { tag: 3, a: 3, b: 1, c: -4, d: 1 } },
        CResWide { outer: 1, w: CWide { tag: 2, a: 2, b: 7, c: -8, d: 9 } },
        CResWide { outer: 3, w: CWide { tag: 0, a: 11, b: 12, c: 13, d: 14 } },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CResWide>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * std::mem::size_of::<CResWide>()) as *mut CResWide).write(*row)
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
"#,
    )
    .expect("write wide scalar user enum option/result bridge");
    let bridge = temp
        .path()
        .join("libocto_wide_scalar_user_enum_optres_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp
        .path()
        .join("extern_wide_scalar_user_enum_option_results.octo");
    fs::write(
        &source,
        r#"enum Wide:
    Empty
    Pair(Int, Bool)
    Triple(Bool, Int, Int)
    Quad(Int, Bool, Int, Bool)

enum Wide3:
    Empty
    Pair(Int, Bool)
    Triple(Bool, Int, Int)

extern "C":
    def rs_opt_make() -> Option[Wide]
    def rs_opt_none() -> Option[Wide]
    def rs_opt_bad_outer() -> Option[Wide]
    def rs_opt_echo(x: Option[Wide]) -> Option[Wide]
    def rs_res_make_ok() -> Result[Wide, Wide3]
    def rs_res_make_err() -> Result[Wide, Wide3]
    def rs_res_bad_outer() -> Result[Wide, Wide3]
    def rs_res_bad_inner() -> Result[Wide, Wide3]
    def rs_res_echo(x: Result[Wide, Wide3]) -> Result[Wide, Wide3]
    def rs_opt_rows_echo(xs: List[Option[Wide]]) -> List[Option[Wide]]
    def rs_res_rows_echo(xs: List[Result[Wide, Wide3]]) -> List[Result[Wide, Wide3]]
    def rs_opt_rows_make() -> List[Option[Wide]]
    def rs_res_rows_make() -> List[Result[Wide, Wide3]]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def show_wide(w: Wide):
    match w:
        case Wide.Empty:
            print(0)
            print(0)
            print(0)
            print(0)
            print(0)
        case Wide.Pair(a, b):
            print(1)
            print(a)
            print(bit(b))
            print(0)
            print(0)
        case Wide.Triple(b, a, c):
            print(2)
            print(bit(b))
            print(a)
            print(c)
            print(0)
        case Wide.Quad(a, b, c, d):
            print(3)
            print(a)
            print(bit(b))
            print(c)
            print(bit(d))

def show_wide3(w: Wide3):
    match w:
        case Wide3.Empty:
            print(0)
            print(0)
            print(0)
            print(0)
        case Wide3.Pair(a, b):
            print(1)
            print(a)
            print(bit(b))
            print(0)
        case Wide3.Triple(b, a, c):
            print(2)
            print(bit(b))
            print(a)
            print(c)

def show_opt(o: Option[Wide]):
    match o:
        case Some(w):
            print(0)
            show_wide(w)
        case None:
            print(1)
            print(0)
            print(0)
            print(0)
            print(0)
            print(0)

def show_res(r: Result[Wide, Wide3]):
    match r:
        case Ok(w):
            print(0)
            show_wide(w)
        case Err(e):
            print(1)
            show_wide3(e)
            print(0)

def main():
    show_opt(rs_opt_make())
    show_opt(rs_opt_none())
    show_opt(rs_opt_bad_outer())
    show_opt(rs_opt_echo(Some(Wide.Quad(1, True, 2, False))))
    show_res(rs_res_make_ok())
    show_res(rs_res_make_err())
    show_res(rs_res_bad_outer())
    show_res(rs_res_bad_inner())
    show_res(rs_res_echo(Err(Wide3.Triple(False, -1, 4))))
    os: List[Option[Wide]] = [Some(Wide.Pair(2, False)), None]
    oy: List[Option[Wide]] = rs_opt_rows_echo(os)
    for i in 0..len(oy):
        show_opt(oy[i])
    oz: List[Option[Wide]] = rs_opt_rows_make()
    for i in 0..len(oz):
        show_opt(oz[i])
    rs: List[Result[Wide, Wide3]] = [Ok(Wide.Quad(1, True, 2, False)), Err(Wide3.Pair(4, False))]
    ry: List[Result[Wide, Wide3]] = rs_res_rows_echo(rs)
    for i in 0..len(ry):
        show_res(ry[i])
    rz: List[Result[Wide, Wide3]] = rs_res_rows_make()
    for i in 0..len(rz):
        show_res(rz[i])
"#,
    )
    .expect("write extern wide scalar user enum option/result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "0\n1\n3\n1\n0\n0\n1\n0\n0\n0\n0\n0\n1\n0\n0\n0\n0\n0\n0\n3\n1\n1\n2\n0\n0\n3\n7\n1\n-3\n0\n1\n2\n1\n-4\n9\n0\n1\n1\n5\n1\n0\n0\n0\n3\n2\n0\n-5\n1\n1\n2\n0\n-1\n4\n0\n0\n1\n2\n0\n0\n0\n1\n0\n0\n0\n0\n0\n0\n1\n2\n1\n0\n0\n1\n0\n0\n0\n0\n0\n0\n3\n6\n1\n-2\n0\n0\n3\n1\n1\n2\n0\n1\n1\n4\n0\n0\n0\n0\n3\n3\n1\n-4\n1\n1\n2\n1\n7\n-8\n0\n1\n0\n0\n0\n0\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_wide_scalar_struct_and_tuple_option_results_and_lists() {
    let temp = TempDir::new("library-wide-scalar-struct-tuple-option-results");
    let source = temp
        .path()
        .join("owned_wide_scalar_struct_tuple_option_results.octo");
    fs::write(
        &source,
        r#"struct Wide:
    a: Int
    b: Bool
    c: Int
    d: Bool

struct Narrow:
    a: Int
    b: Bool
    c: Int

export "C" def echo_opt(x: Option[Wide]) -> Option[Wide]:
    return x

export "C" def make_opt() -> Option[Wide]:
    return Some(Wide(7, True, -3, False))

export "C" def make_none() -> Option[Wide]:
    none_opt: Option[Wide] = None
    return none_opt

export "C" def echo_res(x: Result[Wide, Narrow]) -> Result[Wide, Narrow]:
    return x

export "C" def make_res_ok() -> Result[Wide, Narrow]:
    return Ok(Wide(1, False, 2, True))

export "C" def make_res_err() -> Result[Wide, Narrow]:
    return Err(Narrow(-4, True, 9))

export "C" def echo_opt_rows(xs: List[Option[Wide]]) -> List[Option[Wide]]:
    return xs

export "C" def make_opt_rows() -> List[Option[Wide]]:
    return [Some(Wide(1, True, 2, False)), None]

export "C" def echo_res_rows(xs: List[Result[Wide, Narrow]]) -> List[Result[Wide, Narrow]]:
    return xs

export "C" def make_res_rows() -> List[Result[Wide, Narrow]]:
    return [Ok(Wide(2, False, -3, True)), Err(Narrow(7, True, 0))]

export "C" def tup_echo_opt(x: Option[(Int, Bool, Int)]) -> Option[(Int, Bool, Int)]:
    return x

export "C" def tup_make_opt() -> Option[(Int, Bool, Int)]:
    return Some((7, True, -3))

export "C" def tup_make_none() -> Option[(Int, Bool, Int)]:
    none_opt: Option[(Int, Bool, Int)] = None
    return none_opt

export "C" def tup_echo_res(x: Result[(Int, Bool, Int), (Bool, Int)]) -> Result[(Int, Bool, Int), (Bool, Int)]:
    return x

export "C" def tup_make_res_ok() -> Result[(Int, Bool, Int), (Bool, Int)]:
    return Ok((1, False, 2))

export "C" def tup_make_res_err() -> Result[(Int, Bool, Int), (Bool, Int)]:
    return Err((True, -4))

export "C" def tup_echo_opt_rows(xs: List[Option[(Int, Bool, Int)]]) -> List[Option[(Int, Bool, Int)]]:
    return xs

export "C" def tup_make_opt_rows() -> List[Option[(Int, Bool, Int)]]:
    return [Some((1, True, 2)), None]

export "C" def tup_echo_res_rows(xs: List[Result[(Int, Bool, Int), (Bool, Int)]]) -> List[Result[(Int, Bool, Int), (Bool, Int)]]:
    return xs

export "C" def tup_make_res_rows() -> List[Result[(Int, Bool, Int), (Bool, Int)]]:
    return [Ok((2, False, -3)), Err((True, 7))]
"#,
    )
    .expect("write wide scalar struct/tuple option/result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libwidestructoptown.a");
    let llvm_archive = temp.path().join("libwidestructoptllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CStructOpt { outer: i64, a: i64, b: i64, c: i64, d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CStructRes { outer: i64, a: i64, b: i64, c: i64, d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CTupleOpt { outer: i64, a: i64, b: i64, c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CTupleRes { outer: i64, a: i64, b: i64, c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_opt(x: CStructOpt) -> CStructOpt;
    fn make_opt() -> CStructOpt;
    fn make_none() -> CStructOpt;
    fn echo_res(x: CStructRes) -> CStructRes;
    fn make_res_ok() -> CStructRes;
    fn make_res_err() -> CStructRes;
    fn echo_opt_rows(xs: CList) -> CList;
    fn make_opt_rows() -> CList;
    fn echo_res_rows(xs: CList) -> CList;
    fn make_res_rows() -> CList;
    fn tup_echo_opt(x: CTupleOpt) -> CTupleOpt;
    fn tup_make_opt() -> CTupleOpt;
    fn tup_make_none() -> CTupleOpt;
    fn tup_echo_res(x: CTupleRes) -> CTupleRes;
    fn tup_make_res_ok() -> CTupleRes;
    fn tup_make_res_err() -> CTupleRes;
    fn tup_echo_opt_rows(xs: CList) -> CList;
    fn tup_make_opt_rows() -> CList;
    fn tup_echo_res_rows(xs: CList) -> CList;
    fn tup_make_res_rows() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn take_rows<T: Copy>(list: CList) -> Vec<T> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const T, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn struct_opt_text(o: CStructOpt) -> String {
    format!("{},{},{},{},{}", o.outer, o.a, o.b, o.c, o.d)
}
fn struct_res_text(r: CStructRes) -> String {
    format!("{},{},{},{},{}", r.outer, r.a, r.b, r.c, r.d)
}
fn tuple_opt_text(o: CTupleOpt) -> String {
    format!("{},{},{},{}", o.outer, o.a, o.b, o.c)
}
fn tuple_res_text(r: CTupleRes) -> String {
    format!("{},{},{},{}", r.outer, r.a, r.b, r.c)
}
fn rows_text<T: Copy>(rows: &[T], render: fn(T) -> String) -> String {
    format!(
        "{}:{}",
        rows.len(),
        rows.iter().map(|r| render(*r)).collect::<Vec<_>>().join(";")
    )
}
fn main() {
    unsafe {
        let o = echo_opt(CStructOpt { outer: 0, a: 9, b: 2, c: -2, d: 5 });
        println!("echo_opt_some={}", struct_opt_text(o));
        let o = echo_opt(CStructOpt { outer: 7, a: 5, b: 1, c: 2, d: 3 });
        println!("echo_opt_none={}", struct_opt_text(o));
        println!("make_opt={}", struct_opt_text(make_opt()));
        println!("make_none={}", struct_opt_text(make_none()));
        println!("echo_res_ok={}", struct_res_text(echo_res(CStructRes { outer: 0, a: 2, b: 0, c: -3, d: 1 })));
        println!("echo_res_err={}", struct_res_text(echo_res(CStructRes { outer: 2, a: 5, b: -7, c: 8, d: 99 })));
        println!("make_res_ok={}", struct_res_text(make_res_ok()));
        println!("make_res_err={}", struct_res_text(make_res_err()));
        let ptr = octo_alloc(3 * std::mem::size_of::<CStructOpt>() as i64);
        (ptr as *mut CStructOpt).write(CStructOpt { outer: 0, a: 1, b: 1, c: 99, d: 99 });
        (ptr.add(std::mem::size_of::<CStructOpt>()) as *mut CStructOpt).write(CStructOpt { outer: 1, a: 2, b: 3, c: 4, d: 5 });
        (ptr.add(2 * std::mem::size_of::<CStructOpt>()) as *mut CStructOpt).write(CStructOpt { outer: 0, a: 9, b: 4, c: 0, d: -5 });
        let out = take_rows::<CStructOpt>(echo_opt_rows(CList { ptr, len: 3 }));
        println!("echo_opt_rows={}", rows_text(&out, struct_opt_text));
        let out = take_rows::<CStructOpt>(make_opt_rows());
        println!("make_opt_rows={}", rows_text(&out, struct_opt_text));
        let ptr = octo_alloc(2 * std::mem::size_of::<CStructRes>() as i64);
        (ptr as *mut CStructRes).write(CStructRes { outer: 0, a: 2, b: 0, c: 6, d: 7 });
        (ptr.add(std::mem::size_of::<CStructRes>()) as *mut CStructRes).write(CStructRes { outer: 5, a: 2, b: 9, c: 1, d: -3 });
        let out = take_rows::<CStructRes>(echo_res_rows(CList { ptr, len: 2 }));
        println!("echo_res_rows={}", rows_text(&out, struct_res_text));
        let out = take_rows::<CStructRes>(make_res_rows());
        println!("make_res_rows={}", rows_text(&out, struct_res_text));
        let o = tup_echo_opt(CTupleOpt { outer: 0, a: 9, b: 2, c: -3 });
        println!("echo_tup_opt_some={}", tuple_opt_text(o));
        let o = tup_echo_opt(CTupleOpt { outer: 7, a: 1, b: 1, c: 1 });
        println!("echo_tup_opt_none={}", tuple_opt_text(o));
        println!("make_tup_opt={}", tuple_opt_text(tup_make_opt()));
        println!("make_tup_none={}", tuple_opt_text(tup_make_none()));
        println!("echo_tup_res_ok={}", tuple_res_text(tup_echo_res(CTupleRes { outer: 0, a: 2, b: 0, c: -3 })));
        println!("echo_tup_res_err={}", tuple_res_text(tup_echo_res(CTupleRes { outer: 5, a: 1, b: -7, c: 99 })));
        println!("make_tup_res_ok={}", tuple_res_text(tup_make_res_ok()));
        println!("make_tup_res_err={}", tuple_res_text(tup_make_res_err()));
        let ptr = octo_alloc(3 * std::mem::size_of::<CTupleOpt>() as i64);
        (ptr as *mut CTupleOpt).write(CTupleOpt { outer: 0, a: 1, b: 1, c: 99 });
        (ptr.add(std::mem::size_of::<CTupleOpt>()) as *mut CTupleOpt).write(CTupleOpt { outer: 1, a: 2, b: 3, c: 4 });
        (ptr.add(2 * std::mem::size_of::<CTupleOpt>()) as *mut CTupleOpt).write(CTupleOpt { outer: 0, a: 9, b: 4, c: -5 });
        let out = take_rows::<CTupleOpt>(tup_echo_opt_rows(CList { ptr, len: 3 }));
        println!("echo_tup_opt_rows={}", rows_text(&out, tuple_opt_text));
        let out = take_rows::<CTupleOpt>(tup_make_opt_rows());
        println!("make_tup_opt_rows={}", rows_text(&out, tuple_opt_text));
        let ptr = octo_alloc(2 * std::mem::size_of::<CTupleRes>() as i64);
        (ptr as *mut CTupleRes).write(CTupleRes { outer: 0, a: 2, b: 0, c: -3 });
        (ptr.add(std::mem::size_of::<CTupleRes>()) as *mut CTupleRes).write(CTupleRes { outer: 5, a: 1, b: 1, c: -9 });
        let out = take_rows::<CTupleRes>(tup_echo_res_rows(CList { ptr, len: 2 }));
        println!("echo_tup_res_rows={}", rows_text(&out, tuple_res_text));
        let out = take_rows::<CTupleRes>(tup_make_res_rows());
        println!("make_tup_res_rows={}", rows_text(&out, tuple_res_text));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write wide scalar struct/tuple option/result host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=widestructoptown", "host-owned");
    let llvm_host = compile_host("static=widestructoptllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_opt_some=0,9,1,-2,1\necho_opt_none=1,0,0,0,0\nmake_opt=0,7,1,-3,0\nmake_none=1,0,0,0,0\necho_res_ok=0,2,0,-3,1\necho_res_err=1,5,1,8,0\nmake_res_ok=0,1,0,2,1\nmake_res_err=1,-4,1,9,0\necho_opt_rows=3:0,1,1,99,1;1,0,0,0,0;0,9,1,0,1\nmake_opt_rows=2:0,1,1,2,0;1,0,0,0,0\necho_res_rows=2:0,2,0,6,1;1,2,1,1,0\nmake_res_rows=2:0,2,0,-3,1;1,7,1,0,0\necho_tup_opt_some=0,9,1,-3\necho_tup_opt_none=1,0,0,0\nmake_tup_opt=0,7,1,-3\nmake_tup_none=1,0,0,0\necho_tup_res_ok=0,2,0,-3\necho_tup_res_err=1,1,-7,0\nmake_tup_res_ok=0,1,0,2\nmake_tup_res_err=1,1,-4,0\necho_tup_opt_rows=3:0,1,1,99;1,0,0,0;0,9,1,-5\nmake_tup_opt_rows=2:0,1,1,2;1,0,0,0\necho_tup_res_rows=2:0,2,0,-3;1,1,1,0\nmake_tup_res_rows=2:0,2,0,-3;1,1,7,0\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_wide_scalar_struct_and_tuple_option_results_match_llvm() {
    let temp = TempDir::new("extern-wide-scalar-struct-tuple-option-results");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStructOpt { pub outer: i64, pub a: i64, pub b: i64, pub c: i64, pub d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CStructRes { pub outer: i64, pub a: i64, pub b: i64, pub c: i64, pub d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTupleOpt { pub outer: i64, pub a: i64, pub b: i64, pub c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CTupleRes { pub outer: i64, pub a: i64, pub b: i64, pub c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_make() -> CStructOpt {
    CStructOpt { outer: 0, a: 7, b: 1, c: -3, d: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_none() -> CStructOpt {
    CStructOpt { outer: 1, a: 0, b: 0, c: 0, d: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_echo(x: CStructOpt) -> CStructOpt {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_ok() -> CStructRes {
    CStructRes { outer: 0, a: 1, b: 0, c: 2, d: 1 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_err() -> CStructRes {
    CStructRes { outer: 1, a: -4, b: 1, c: 9, d: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_echo(x: CStructRes) -> CStructRes {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows_echo(xs: CList) -> CList {
    xs
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows_make() -> CList {
    let rows = [
        CStructOpt { outer: 0, a: 1, b: 1, c: 2, d: 0 },
        CStructOpt { outer: 1, a: 0, b: 0, c: 0, d: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CStructOpt>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * std::mem::size_of::<CStructOpt>()) as *mut CStructOpt).write(*row)
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_rows_make() -> CList {
    let rows = [
        CStructRes { outer: 0, a: 2, b: 0, c: -3, d: 1 },
        CStructRes { outer: 1, a: 7, b: 1, c: 0, d: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CStructRes>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * std::mem::size_of::<CStructRes>()) as *mut CStructRes).write(*row)
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_opt_make() -> CTupleOpt {
    CTupleOpt { outer: 0, a: 7, b: 1, c: -3 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_opt_echo(x: CTupleOpt) -> CTupleOpt {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_res_ok() -> CTupleRes {
    CTupleRes { outer: 0, a: 1, b: 0, c: 2 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_res_err() -> CTupleRes {
    CTupleRes { outer: 1, a: 1, b: -4, c: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_res_echo(x: CTupleRes) -> CTupleRes {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_opt_rows_make() -> CList {
    let rows = [
        CTupleOpt { outer: 0, a: 1, b: 1, c: 2 },
        CTupleOpt { outer: 1, a: 0, b: 0, c: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CTupleOpt>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * std::mem::size_of::<CTupleOpt>()) as *mut CTupleOpt).write(*row)
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_res_rows_make() -> CList {
    let rows = [
        CTupleRes { outer: 0, a: 2, b: 0, c: -3 },
        CTupleRes { outer: 1, a: 1, b: 7, c: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CTupleRes>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe {
            (ptr.add(index * std::mem::size_of::<CTupleRes>()) as *mut CTupleRes).write(*row)
        };
    }
    CList { ptr, len: rows.len() as i64 }
}
"#,
    )
    .expect("write wide scalar struct/tuple option/result bridge");
    let bridge = temp
        .path()
        .join("libocto_wide_scalar_struct_tuple_optres_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp
        .path()
        .join("extern_wide_scalar_struct_tuple_option_results.octo");
    fs::write(
        &source,
        r#"struct Wide:
    a: Int
    b: Bool
    c: Int
    d: Bool

struct Narrow:
    a: Int
    b: Bool
    c: Int

extern "C":
    def rs_opt_make() -> Option[Wide]
    def rs_opt_none() -> Option[Wide]
    def rs_opt_echo(x: Option[Wide]) -> Option[Wide]
    def rs_res_ok() -> Result[Wide, Narrow]
    def rs_res_err() -> Result[Wide, Narrow]
    def rs_res_echo(x: Result[Wide, Narrow]) -> Result[Wide, Narrow]
    def rs_opt_rows_echo(xs: List[Option[Wide]]) -> List[Option[Wide]]
    def rs_opt_rows_make() -> List[Option[Wide]]
    def rs_res_rows_make() -> List[Result[Wide, Narrow]]
    def rs_tup_opt_make() -> Option[(Int, Bool, Int)]
    def rs_tup_opt_echo(x: Option[(Int, Bool, Int)]) -> Option[(Int, Bool, Int)]
    def rs_tup_res_ok() -> Result[(Int, Bool, Int), (Bool, Int)]
    def rs_tup_res_err() -> Result[(Int, Bool, Int), (Bool, Int)]
    def rs_tup_res_echo(x: Result[(Int, Bool, Int), (Bool, Int)]) -> Result[(Int, Bool, Int), (Bool, Int)]
    def rs_tup_opt_rows_make() -> List[Option[(Int, Bool, Int)]]
    def rs_tup_res_rows_make() -> List[Result[(Int, Bool, Int), (Bool, Int)]]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def show_struct_opt(o: Option[Wide]):
    match o:
        case Some(w):
            print(0)
            print(w.a)
            print(bit(w.b))
            print(w.c)
            print(bit(w.d))
        case None:
            print(1)
            print(0)
            print(0)
            print(0)
            print(0)

def show_struct_res(r: Result[Wide, Narrow]):
    match r:
        case Ok(w):
            print(0)
            print(w.a)
            print(bit(w.b))
            print(w.c)
            print(bit(w.d))
        case Err(e):
            print(1)
            print(e.a)
            print(bit(e.b))
            print(e.c)
            print(0)

def show_tuple_opt(o: Option[(Int, Bool, Int)]):
    match o:
        case Some(p):
            print(0)
            print(p.0)
            print(bit(p.1))
            print(p.2)
        case None:
            print(1)
            print(0)
            print(0)
            print(0)

def show_tuple_res(r: Result[(Int, Bool, Int), (Bool, Int)]):
    match r:
        case Ok(p):
            print(0)
            print(p.0)
            print(bit(p.1))
            print(p.2)
        case Err(q):
            print(1)
            print(bit(q.0))
            print(q.1)
            print(0)

def main():
    show_struct_opt(rs_opt_make())
    show_struct_opt(rs_opt_none())
    show_struct_opt(rs_opt_echo(Some(Wide(9, True, -2, False))))
    show_struct_res(rs_res_ok())
    show_struct_res(rs_res_err())
    show_struct_res(rs_res_echo(Err(Narrow(5, False, 8))))
    os: List[Option[Wide]] = [Some(Wide(1, True, 2, False)), None]
    oy: List[Option[Wide]] = rs_opt_rows_echo(os)
    for i in 0..len(oy):
        show_struct_opt(oy[i])
    oz: List[Option[Wide]] = rs_opt_rows_make()
    for i in 0..len(oz):
        show_struct_opt(oz[i])
    rz: List[Result[Wide, Narrow]] = rs_res_rows_make()
    for i in 0..len(rz):
        show_struct_res(rz[i])
    show_tuple_opt(rs_tup_opt_make())
    show_tuple_opt(rs_tup_opt_echo(Some((9, True, -2))))
    show_tuple_res(rs_tup_res_ok())
    show_tuple_res(rs_tup_res_err())
    show_tuple_res(rs_tup_res_echo(Ok((2, False, -3))))
    tz: List[Option[(Int, Bool, Int)]] = rs_tup_opt_rows_make()
    for i in 0..len(tz):
        show_tuple_opt(tz[i])
    tr: List[Result[(Int, Bool, Int), (Bool, Int)]] = rs_tup_res_rows_make()
    for i in 0..len(tr):
        show_tuple_res(tr[i])
"#,
    )
    .expect("write extern wide scalar struct/tuple option/result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "0\n7\n1\n-3\n0\n1\n0\n0\n0\n0\n0\n9\n1\n-2\n0\n0\n1\n0\n2\n1\n1\n-4\n1\n9\n0\n1\n5\n0\n8\n0\n0\n1\n1\n2\n0\n1\n0\n0\n0\n0\n0\n1\n1\n2\n0\n1\n0\n0\n0\n0\n0\n2\n0\n-3\n1\n1\n7\n1\n0\n0\n0\n7\n1\n-3\n0\n9\n1\n-2\n0\n1\n0\n2\n1\n1\n-4\n0\n0\n2\n0\n-3\n0\n1\n1\n2\n1\n0\n0\n0\n0\n2\n0\n-3\n1\n1\n7\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_scalar_vector_option_results_and_lists() {
    let temp = TempDir::new("library-scalar-vector-option-results");
    let source = temp.path().join("owned_scalar_vector_option_results.octo");
    fs::write(
        &source,
        r#"export "C" def echo_opt(x: Option[Vector[Int, 4]]) -> Option[Vector[Int, 4]]:
    return x

export "C" def make_opt() -> Option[Vector[Int, 4]]:
    return Some([7, -2, 3, 4])

export "C" def make_none() -> Option[Vector[Int, 4]]:
    none_opt: Option[Vector[Int, 4]] = None
    return none_opt

export "C" def bool_echo_opt(x: Option[Vector[Bool, 1]]) -> Option[Vector[Bool, 1]]:
    return x

export "C" def bool_make_none() -> Option[Vector[Bool, 1]]:
    none_opt: Option[Vector[Bool, 1]] = None
    return none_opt

export "C" def echo_res(x: Result[Vector[Int, 4], Vector[Bool, 2]]) -> Result[Vector[Int, 4], Vector[Bool, 2]]:
    return x

export "C" def make_res_ok() -> Result[Vector[Int, 4], Vector[Bool, 2]]:
    return Ok([1, 2, 3, 4])

export "C" def make_res_err() -> Result[Vector[Int, 4], Vector[Bool, 2]]:
    return Err([True, False])

export "C" def res11_echo(x: Result[Vector[Bool, 1], Vector[Bool, 1]]) -> Result[Vector[Bool, 1], Vector[Bool, 1]]:
    return x

export "C" def res11_make_ok() -> Result[Vector[Bool, 1], Vector[Bool, 1]]:
    v: Vector[Bool, 1] = [True]
    return Ok(v)

export "C" def res11_make_err() -> Result[Vector[Bool, 1], Vector[Bool, 1]]:
    v: Vector[Bool, 1] = [False]
    return Err(v)

export "C" def echo_opt_rows(xs: List[Option[Vector[Int, 4]]]) -> List[Option[Vector[Int, 4]]]:
    return xs

export "C" def make_opt_rows() -> List[Option[Vector[Int, 4]]]:
    none_opt: Option[Vector[Int, 4]] = None
    return [Some([1, 2, 3, 4]), none_opt]

export "C" def bool_echo_rows(xs: List[Option[Vector[Bool, 1]]]) -> List[Option[Vector[Bool, 1]]]:
    return xs

export "C" def bool_make_rows() -> List[Option[Vector[Bool, 1]]]:
    v: Vector[Bool, 1] = [True]
    none_opt: Option[Vector[Bool, 1]] = None
    return [Some(v), none_opt]

export "C" def res_echo_rows(xs: List[Result[Vector[Int, 4], Vector[Bool, 2]]]) -> List[Result[Vector[Int, 4], Vector[Bool, 2]]]:
    return xs

export "C" def make_res_rows() -> List[Result[Vector[Int, 4], Vector[Bool, 2]]]:
    return [Ok([1, 2, 3, 4]), Err([True, False])]

export "C" def res11_echo_rows(xs: List[Result[Vector[Bool, 1], Vector[Bool, 1]]]) -> List[Result[Vector[Bool, 1], Vector[Bool, 1]]]:
    return xs

export "C" def res11_make_rows() -> List[Result[Vector[Bool, 1], Vector[Bool, 1]]]:
    v: Vector[Bool, 1] = [True]
    w: Vector[Bool, 1] = [False]
    return [Ok(v), Err(w)]
"#,
    )
    .expect("write scalar vector option/result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libvecoptown.a");
    let llvm_archive = temp.path().join("libvecoptllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct OptVec4 { outer: i64, w0: i64, w1: i64, w2: i64, w3: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct OptVec1 { outer: i64, w0: i64, pad: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct ResVec42 { outer: i64, w0: i64, w1: i64, w2: i64, w3: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct ResVec11 { outer: i64, w0: i64, pad: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_opt(x: OptVec4) -> OptVec4;
    fn make_opt() -> OptVec4;
    fn make_none() -> OptVec4;
    fn bool_echo_opt(x: OptVec1) -> OptVec1;
    fn bool_make_none() -> OptVec1;
    fn echo_res(x: ResVec42) -> ResVec42;
    fn make_res_ok() -> ResVec42;
    fn make_res_err() -> ResVec42;
    fn res11_echo(x: ResVec11) -> ResVec11;
    fn res11_make_ok() -> ResVec11;
    fn res11_make_err() -> ResVec11;
    fn echo_opt_rows(xs: CList) -> CList;
    fn make_opt_rows() -> CList;
    fn bool_echo_rows(xs: CList) -> CList;
    fn bool_make_rows() -> CList;
    fn res_echo_rows(xs: CList) -> CList;
    fn make_res_rows() -> CList;
    fn res11_echo_rows(xs: CList) -> CList;
    fn res11_make_rows() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn show4(o: OptVec4) -> String { format!("{},{},{},{},{}", o.outer, o.w0, o.w1, o.w2, o.w3) }
fn show1(o: OptVec1) -> String { format!("{},{},{}", o.outer, o.w0, o.pad) }
fn showr4(o: ResVec42) -> String { format!("{},{},{},{},{}", o.outer, o.w0, o.w1, o.w2, o.w3) }
fn showr1(o: ResVec11) -> String { format!("{},{},{}", o.outer, o.w0, o.pad) }
fn take_rows<T: Copy>(list: CList) -> Vec<T> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const T, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn rows_text<T: Copy>(rows: &[T], render: fn(T) -> String) -> String {
    format!(
        "{}:{}",
        rows.len(),
        rows.iter().map(|r| render(*r)).collect::<Vec<_>>().join(";")
    )
}
fn main() {
    unsafe {
        println!("echo_some={}", show4(echo_opt(OptVec4 { outer: 0, w0: 9, w1: 2, w2: -2, w3: 5 })));
        println!("echo_none={}", show4(echo_opt(OptVec4 { outer: 7, w0: 5, w1: 6, w2: 7, w3: 8 })));
        println!("make_opt={}", show4(make_opt()));
        println!("make_none={}", show4(make_none()));
        println!("bool_some={}", show1(bool_echo_opt(OptVec1 { outer: 0, w0: 7, pad: 99 })));
        println!("bool_none={}", show1(bool_echo_opt(OptVec1 { outer: 1, w0: 7, pad: 99 })));
        println!("bool_make_none={}", show1(bool_make_none()));
        println!("res_ok={}", showr4(echo_res(ResVec42 { outer: 0, w0: 1, w1: 2, w2: 3, w3: 4 })));
        println!("res_err={}", showr4(echo_res(ResVec42 { outer: 5, w0: 7, w1: 0, w2: 99, w3: 99 })));
        println!("make_res_ok={}", showr4(make_res_ok()));
        println!("make_res_err={}", showr4(make_res_err()));
        println!("res11_ok={}", showr1(res11_echo(ResVec11 { outer: 0, w0: 5, pad: 9 })));
        println!("res11_err={}", showr1(res11_echo(ResVec11 { outer: 1, w0: 0, pad: 9 })));
        println!("res11_make_ok={}", showr1(res11_make_ok()));
        println!("res11_make_err={}", showr1(res11_make_err()));
        let ptr = octo_alloc(2 * std::mem::size_of::<OptVec4>() as i64);
        (ptr as *mut OptVec4).write(OptVec4 { outer: 0, w0: 1, w1: 2, w2: 3, w3: 4 });
        (ptr.add(std::mem::size_of::<OptVec4>()) as *mut OptVec4).write(OptVec4 { outer: 1, w0: 5, w1: 6, w2: 7, w3: 8 });
        let out = take_rows::<OptVec4>(echo_opt_rows(CList { ptr, len: 2 }));
        println!("echo_rows={}", rows_text(&out, show4));
        let out = take_rows::<OptVec4>(make_opt_rows());
        println!("make_rows={}", rows_text(&out, show4));
        let ptr = octo_alloc(2 * std::mem::size_of::<OptVec1>() as i64);
        (ptr as *mut OptVec1).write(OptVec1 { outer: 0, w0: 7, pad: 99 });
        (ptr.add(std::mem::size_of::<OptVec1>()) as *mut OptVec1).write(OptVec1 { outer: 1, w0: 1, pad: 99 });
        let out = take_rows::<OptVec1>(bool_echo_rows(CList { ptr, len: 2 }));
        println!("bool_echo_rows={}", rows_text(&out, show1));
        let out = take_rows::<OptVec1>(bool_make_rows());
        println!("bool_make_rows={}", rows_text(&out, show1));
        let ptr = octo_alloc(2 * std::mem::size_of::<ResVec42>() as i64);
        (ptr as *mut ResVec42).write(ResVec42 { outer: 0, w0: 1, w1: 2, w2: 3, w3: 4 });
        (ptr.add(std::mem::size_of::<ResVec42>()) as *mut ResVec42).write(ResVec42 { outer: 5, w0: 7, w1: 0, w2: 1, w3: 1 });
        let out = take_rows::<ResVec42>(res_echo_rows(CList { ptr, len: 2 }));
        println!("res_echo_rows={}", rows_text(&out, showr4));
        let out = take_rows::<ResVec42>(make_res_rows());
        println!("res_make_rows={}", rows_text(&out, showr4));
        let ptr = octo_alloc(2 * std::mem::size_of::<ResVec11>() as i64);
        (ptr as *mut ResVec11).write(ResVec11 { outer: 0, w0: 5, pad: 9 });
        (ptr.add(std::mem::size_of::<ResVec11>()) as *mut ResVec11).write(ResVec11 { outer: 1, w0: 0, pad: 9 });
        let out = take_rows::<ResVec11>(res11_echo_rows(CList { ptr, len: 2 }));
        println!("res11_echo_rows={}", rows_text(&out, showr1));
        let out = take_rows::<ResVec11>(res11_make_rows());
        println!("res11_make_rows={}", rows_text(&out, showr1));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write scalar vector option/result host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=vecoptown", "host-owned");
    let llvm_host = compile_host("static=vecoptllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_some=0,9,2,-2,5\necho_none=1,0,0,0,0\nmake_opt=0,7,-2,3,4\nmake_none=1,0,0,0,0\nbool_some=0,1,0\nbool_none=1,0,0\nbool_make_none=1,0,0\nres_ok=0,1,2,3,4\nres_err=1,1,0,0,0\nmake_res_ok=0,1,2,3,4\nmake_res_err=1,1,0,0,0\nres11_ok=0,1,0\nres11_err=1,0,0\nres11_make_ok=0,1,0\nres11_make_err=1,0,0\necho_rows=2:0,1,2,3,4;1,0,0,0,0\nmake_rows=2:0,1,2,3,4;1,0,0,0,0\nbool_echo_rows=2:0,1,0;1,0,0\nbool_make_rows=2:0,1,0;1,0,0\nres_echo_rows=2:0,1,2,3,4;1,1,0,0,0\nres_make_rows=2:0,1,2,3,4;1,1,0,0,0\nres11_echo_rows=2:0,1,0;1,0,0\nres11_make_rows=2:0,1,0;1,0,0\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_scalar_vector_option_results_match_llvm() {
    let temp = TempDir::new("extern-scalar-vector-option-results");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptVec4 { pub outer: i64, pub w0: i64, pub w1: i64, pub w2: i64, pub w3: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptVec1 { pub outer: i64, pub w0: i64, pub pad: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResVec42 { pub outer: i64, pub w0: i64, pub w1: i64, pub w2: i64, pub w3: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResVec11 { pub outer: i64, pub w0: i64, pub pad: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_make() -> OptVec4 {
    OptVec4 { outer: 0, w0: 7, w1: -2, w2: 3, w3: 4 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_none() -> OptVec4 {
    OptVec4 { outer: 1, w0: 0, w1: 0, w2: 0, w3: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_echo(x: OptVec4) -> OptVec4 {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_bool_make() -> OptVec1 {
    OptVec1 { outer: 0, w0: 1, pad: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_bool_echo(x: OptVec1) -> OptVec1 {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_ok() -> ResVec42 {
    ResVec42 { outer: 0, w0: 1, w1: 2, w2: 3, w3: 4 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_err() -> ResVec42 {
    ResVec42 { outer: 1, w0: 1, w1: 0, w2: 0, w3: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_echo(x: ResVec42) -> ResVec42 {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res11_ok() -> ResVec11 {
    ResVec11 { outer: 0, w0: 1, pad: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res11_err() -> ResVec11 {
    ResVec11 { outer: 1, w0: 0, pad: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res11_echo(x: ResVec11) -> ResVec11 {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows_make() -> CList {
    let rows = [
        OptVec4 { outer: 0, w0: 1, w1: 2, w2: 3, w3: 4 },
        OptVec4 { outer: 1, w0: 0, w1: 0, w2: 0, w3: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<OptVec4>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<OptVec4>()) as *mut OptVec4).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_bool_rows_make() -> CList {
    let rows = [
        OptVec1 { outer: 0, w0: 1, pad: 0 },
        OptVec1 { outer: 1, w0: 0, pad: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<OptVec1>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<OptVec1>()) as *mut OptVec1).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_rows_make() -> CList {
    let rows = [
        ResVec42 { outer: 0, w0: 1, w1: 2, w2: 3, w3: 4 },
        ResVec42 { outer: 1, w0: 1, w1: 0, w2: 0, w3: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<ResVec42>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<ResVec42>()) as *mut ResVec42).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res11_rows_make() -> CList {
    let rows = [
        ResVec11 { outer: 0, w0: 1, pad: 0 },
        ResVec11 { outer: 1, w0: 0, pad: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<ResVec11>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<ResVec11>()) as *mut ResVec11).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
"#,
    )
    .expect("write scalar vector option/result bridge");
    let bridge = temp.path().join("libocto_vecopt_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_scalar_vector_option_results.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_opt_make() -> Option[Vector[Int, 4]]
    def rs_opt_none() -> Option[Vector[Int, 4]]
    def rs_opt_echo(x: Option[Vector[Int, 4]]) -> Option[Vector[Int, 4]]
    def rs_bool_make() -> Option[Vector[Bool, 1]]
    def rs_bool_echo(x: Option[Vector[Bool, 1]]) -> Option[Vector[Bool, 1]]
    def rs_res_ok() -> Result[Vector[Int, 4], Vector[Bool, 2]]
    def rs_res_err() -> Result[Vector[Int, 4], Vector[Bool, 2]]
    def rs_res_echo(x: Result[Vector[Int, 4], Vector[Bool, 2]]) -> Result[Vector[Int, 4], Vector[Bool, 2]]
    def rs_res11_ok() -> Result[Vector[Bool, 1], Vector[Bool, 1]]
    def rs_res11_err() -> Result[Vector[Bool, 1], Vector[Bool, 1]]
    def rs_res11_echo(x: Result[Vector[Bool, 1], Vector[Bool, 1]]) -> Result[Vector[Bool, 1], Vector[Bool, 1]]
    def rs_opt_rows_make() -> List[Option[Vector[Int, 4]]]
    def rs_bool_rows_make() -> List[Option[Vector[Bool, 1]]]
    def rs_res_rows_make() -> List[Result[Vector[Int, 4], Vector[Bool, 2]]]
    def rs_res11_rows_make() -> List[Result[Vector[Bool, 1], Vector[Bool, 1]]]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def show_vec4(o: Option[Vector[Int, 4]]):
    match o:
        case Some(v):
            print(0)
            print(v[0])
            print(v[1])
            print(v[2])
            print(v[3])
        case None:
            print(1)
            print(0)
            print(0)
            print(0)
            print(0)

def show_vec1(o: Option[Vector[Bool, 1]]):
    match o:
        case Some(v):
            print(0)
            print(bit(v[0]))
            print(0)
        case None:
            print(1)
            print(0)
            print(0)

def show_res_vec4(r: Result[Vector[Int, 4], Vector[Bool, 2]]):
    match r:
        case Ok(v):
            print(0)
            print(v[0])
            print(v[1])
            print(v[2])
            print(v[3])
        case Err(m):
            print(1)
            print(bit(m[0]))
            print(bit(m[1]))
            print(0)
            print(0)

def show_res_vec11(r: Result[Vector[Bool, 1], Vector[Bool, 1]]):
    match r:
        case Ok(v):
            print(0)
            print(bit(v[0]))
            print(0)
        case Err(m):
            print(1)
            print(bit(m[0]))
            print(0)

def main():
    show_vec4(rs_opt_make())
    show_vec4(rs_opt_none())
    show_vec4(rs_opt_echo(Some([9, 2, -2, 5])))
    show_vec1(rs_bool_make())
    show_vec1(rs_bool_echo(Some([True])))
    show_res_vec4(rs_res_ok())
    show_res_vec4(rs_res_err())
    show_res_vec4(rs_res_echo(Ok([1, 2, 3, 4])))
    show_res_vec11(rs_res11_ok())
    show_res_vec11(rs_res11_err())
    show_res_vec11(rs_res11_echo(Err([True])))
    rows: List[Option[Vector[Int, 4]]] = rs_opt_rows_make()
    for i in 0..len(rows):
        show_vec4(rows[i])
    rows1: List[Option[Vector[Bool, 1]]] = rs_bool_rows_make()
    for i in 0..len(rows1):
        show_vec1(rows1[i])
    rrows: List[Result[Vector[Int, 4], Vector[Bool, 2]]] = rs_res_rows_make()
    for i in 0..len(rrows):
        show_res_vec4(rrows[i])
    r11rows: List[Result[Vector[Bool, 1], Vector[Bool, 1]]] = rs_res11_rows_make()
    for i in 0..len(r11rows):
        show_res_vec11(r11rows[i])
"#,
    )
    .expect("write extern scalar vector option/result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "0\n7\n-2\n3\n4\n1\n0\n0\n0\n0\n0\n9\n2\n-2\n5\n0\n1\n0\n0\n1\n0\n0\n1\n2\n3\n4\n1\n1\n0\n0\n0\n0\n1\n2\n3\n4\n0\n1\n0\n1\n0\n0\n1\n1\n0\n0\n1\n2\n3\n4\n1\n0\n0\n0\n0\n0\n1\n0\n1\n0\n0\n0\n1\n2\n3\n4\n1\n1\n0\n0\n0\n0\n1\n0\n1\n0\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_depth_32_nested_scalar_options() {
    let temp = TempDir::new("library-depth-32-nested-scalar-options");
    let source = temp.path().join("owned_opt32.octo");
    fs::write(
        &source,
        r#"export "C" def opt32_echo(x: Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Int]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Int]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]:
    return x

export "C" def opt32_rows_echo(xs: List[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Int]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]) -> List[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Option[Int]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]]:
    return xs
"#,
    )
    .expect("write depth 32 option library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libopt32own.a");
    let llvm_archive = temp.path().join("libopt32llvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct COption32 { words: [i64; 33] }
#[repr(C)]
struct CList32 { ptr: *mut COption32, len: i64 }
unsafe extern "C" {
    fn opt32_echo(x: COption32) -> COption32;
    fn opt32_rows_echo(xs: CList32) -> CList32;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn show(row: COption32) -> String {
    row.words
        .iter()
        .map(|value| value.to_string())
        .collect::<Vec<_>>()
        .join(",")
}
fn main() {
    unsafe {
        let mut some_words = [0i64; 33];
        some_words[32] = 42;
        println!("some={}", show(opt32_echo(COption32 { words: some_words })));
        let mut none_words = [9i64; 33];
        none_words[0] = 3;
        none_words[32] = 77;
        println!("none={}", show(opt32_echo(COption32 { words: none_words })));
        let mut inner_words = [9i64; 33];
        inner_words[0] = 0;
        inner_words[1] = 0;
        inner_words[2] = 0;
        inner_words[3] = 1;
        inner_words[32] = 99;
        println!(
            "inner={}",
            show(opt32_echo(COption32 { words: inner_words }))
        );
        let ptr = octo_alloc(2 * 33 * 8) as *mut COption32;
        let mut row0 = [0i64; 33];
        row0[32] = 7;
        let mut row1 = [0i64; 33];
        row1[2] = 1;
        ptr.write(COption32 { words: row0 });
        ptr.add(1).write(COption32 { words: row1 });
        let out = opt32_rows_echo(CList32 { ptr, len: 2 });
        let rows = std::slice::from_raw_parts(out.ptr, out.len as usize);
        println!(
            "rows={}",
            rows.iter()
                .map(|row| show(*row))
                .collect::<Vec<_>>()
                .join(";")
        );
        octo_free(out.ptr as *mut u8);
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write depth 32 option host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=opt32own", "host-owned");
    let llvm_host = compile_host("static=opt32llvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let row = |words: &[i64]| {
        words
            .iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join(",")
    };
    let some = row(&[0; 32].iter().copied().chain([42]).collect::<Vec<_>>());
    let none = row(&[1].iter().copied().chain([0; 32]).collect::<Vec<_>>());
    let inner = row(&[0, 0, 0, 1]
        .iter()
        .copied()
        .chain([0; 29])
        .collect::<Vec<_>>());
    let row0 = row(&[0; 32].iter().copied().chain([7]).collect::<Vec<_>>());
    let row1 = row(&[0, 0, 1].iter().copied().chain([0; 30]).collect::<Vec<_>>());
    let expected = format!("some={some}\nnone={none}\ninner={inner}\nrows={row0};{row1}\n");
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_library_exports_nested_scalar_tuples_and_lists() {
    let temp = TempDir::new("library-nested-scalar-tuples");
    let source = temp.path().join("owned_nested_scalar_tuples.octo");
    fs::write(
        &source,
        r#"export "C" def echo_nested(x: (Int, (Bool, Int))) -> (Int, (Bool, Int)):
    return x

export "C" def make_nested() -> ((Int, Bool), (Bool, Int)):
    return ((7, True), (False, -2))

export "C" def echo_nested_rows(xs: List[(Int, (Bool, Int))]) -> List[(Int, (Bool, Int))]:
    return xs

export "C" def make_nested_rows() -> List[(Int, (Bool, Int))]:
    return [(1, (True, 2)), (-3, (False, 4))]

export "C" def echo_nested_opt(x: Option[(Int, (Bool, Int))]) -> Option[(Int, (Bool, Int))]:
    return x

export "C" def make_nested_opt() -> Option[(Int, (Bool, Int))]:
    return Some((7, (True, -3)))

export "C" def make_nested_none() -> Option[(Int, (Bool, Int))]:
    none_opt: Option[(Int, (Bool, Int))] = None
    return none_opt

export "C" def echo_nested_res(x: Result[(Int, (Bool, Int)), ((Bool, Int), Int)]) -> Result[(Int, (Bool, Int)), ((Bool, Int), Int)]:
    return x

export "C" def make_nested_res_ok() -> Result[(Int, (Bool, Int)), ((Bool, Int), Int)]:
    return Ok((1, (False, 2)))

export "C" def make_nested_res_err() -> Result[(Int, (Bool, Int)), ((Bool, Int), Int)]:
    return Err(((True, -4), 9))

export "C" def echo_nested_opt_rows(xs: List[Option[(Int, (Bool, Int))]]) -> List[Option[(Int, (Bool, Int))]]:
    return xs

export "C" def make_nested_opt_rows() -> List[Option[(Int, (Bool, Int))]]:
    none_opt: Option[(Int, (Bool, Int))] = None
    return [Some((1, (True, 2))), none_opt]

export "C" def echo_nested_res_rows(xs: List[Result[(Int, (Bool, Int)), ((Bool, Int), Int)]]) -> List[Result[(Int, (Bool, Int)), ((Bool, Int), Int)]]:
    return xs

export "C" def make_nested_res_rows() -> List[Result[(Int, (Bool, Int)), ((Bool, Int), Int)]]:
    return [Ok((2, (False, -3))), Err(((True, 7), 4))]
"#,
    )
    .expect("write nested scalar tuple library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libnestedown.a");
    let llvm_archive = temp.path().join("libnestedllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    host_runtime(&temp);
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct Nested3 { w0: i64, w1: i64, w2: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct Nested4 { w0: i64, w1: i64, w2: i64, w3: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct OptNested3 { outer: i64, w0: i64, w1: i64, w2: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct ResNested33 { outer: i64, w0: i64, w1: i64, w2: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_nested(x: Nested3) -> Nested3;
    fn make_nested() -> Nested4;
    fn echo_nested_rows(xs: CList) -> CList;
    fn make_nested_rows() -> CList;
    fn echo_nested_opt(x: OptNested3) -> OptNested3;
    fn make_nested_opt() -> OptNested3;
    fn make_nested_none() -> OptNested3;
    fn echo_nested_res(x: ResNested33) -> ResNested33;
    fn make_nested_res_ok() -> ResNested33;
    fn make_nested_res_err() -> ResNested33;
    fn echo_nested_opt_rows(xs: CList) -> CList;
    fn make_nested_opt_rows() -> CList;
    fn echo_nested_res_rows(xs: CList) -> CList;
    fn make_nested_res_rows() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn show3(v: Nested3) -> String { format!("{},{},{}", v.w0, v.w1, v.w2) }
fn show4(v: Nested4) -> String { format!("{},{},{},{}", v.w0, v.w1, v.w2, v.w3) }
fn showo(v: OptNested3) -> String { format!("{},{},{},{}", v.outer, v.w0, v.w1, v.w2) }
fn showr(v: ResNested33) -> String { format!("{},{},{},{}", v.outer, v.w0, v.w1, v.w2) }
fn take_rows<T: Copy>(list: CList) -> Vec<T> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const T, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn rows_text<T: Copy>(rows: &[T], render: fn(T) -> String) -> String {
    format!(
        "{}:{}",
        rows.len(),
        rows.iter().map(|r| render(*r)).collect::<Vec<_>>().join(";")
    )
}
fn main() {
    unsafe {
        println!("echo_norm={}", show3(echo_nested(Nested3 { w0: 5, w1: 7, w2: 9 })));
        println!("echo_false={}", show3(echo_nested(Nested3 { w0: 1, w1: 0, w2: 2 })));
        println!("make_nested={}", show4(make_nested()));
        let ptr = octo_alloc(2 * std::mem::size_of::<Nested3>() as i64);
        (ptr as *mut Nested3).write(Nested3 { w0: 3, w1: 7, w2: -2 });
        (ptr.add(std::mem::size_of::<Nested3>()) as *mut Nested3).write(Nested3 { w0: 4, w1: 0, w2: 8 });
        let out = take_rows::<Nested3>(echo_nested_rows(CList { ptr, len: 2 }));
        println!("echo_rows={}", rows_text(&out, show3));
        let out = take_rows::<Nested3>(make_nested_rows());
        println!("make_rows={}", rows_text(&out, show3));
        println!("opt_some={}", showo(echo_nested_opt(OptNested3 { outer: 0, w0: 5, w1: 7, w2: 9 })));
        println!("opt_none={}", showo(echo_nested_opt(OptNested3 { outer: 6, w0: 5, w1: 7, w2: 9 })));
        println!("make_opt={}", showo(make_nested_opt()));
        println!("make_none={}", showo(make_nested_none()));
        println!("res_ok={}", showr(echo_nested_res(ResNested33 { outer: 0, w0: 1, w1: 7, w2: 2 })));
        println!("res_err={}", showr(echo_nested_res(ResNested33 { outer: 5, w0: 0, w1: 7, w2: 9 })));
        println!("make_res_ok={}", showr(make_nested_res_ok()));
        println!("make_res_err={}", showr(make_nested_res_err()));
        let ptr = octo_alloc(2 * std::mem::size_of::<OptNested3>() as i64);
        (ptr as *mut OptNested3).write(OptNested3 { outer: 0, w0: 1, w1: 7, w2: 2 });
        (ptr.add(std::mem::size_of::<OptNested3>()) as *mut OptNested3).write(OptNested3 { outer: 1, w0: 9, w1: 9, w2: 9 });
        let out = take_rows::<OptNested3>(echo_nested_opt_rows(CList { ptr, len: 2 }));
        println!("echo_opt_rows={}", rows_text(&out, showo));
        let out = take_rows::<OptNested3>(make_nested_opt_rows());
        println!("make_opt_rows={}", rows_text(&out, showo));
        let ptr = octo_alloc(2 * std::mem::size_of::<ResNested33>() as i64);
        (ptr as *mut ResNested33).write(ResNested33 { outer: 0, w0: 1, w1: 7, w2: 2 });
        (ptr.add(std::mem::size_of::<ResNested33>()) as *mut ResNested33).write(ResNested33 { outer: 5, w0: 0, w1: 7, w2: 9 });
        let out = take_rows::<ResNested33>(echo_nested_res_rows(CList { ptr, len: 2 }));
        println!("echo_res_rows={}", rows_text(&out, showr));
        let out = take_rows::<ResNested33>(make_nested_res_rows());
        println!("make_res_rows={}", rows_text(&out, showr));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write nested scalar tuple host fixture");
    let owned_host = compile_host_exe(&host_source, &temp, "static=nestedown", "host-owned");
    let llvm_host = compile_host_exe(&host_source, &temp, "static=nestedllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_norm=5,1,9\necho_false=1,0,2\nmake_nested=7,1,0,-2\necho_rows=2:3,1,-2;4,0,8\nmake_rows=2:1,1,2;-3,0,4\nopt_some=0,5,1,9\nopt_none=1,0,0,0\nmake_opt=0,7,1,-3\nmake_none=1,0,0,0\nres_ok=0,1,1,2\nres_err=1,0,7,9\nmake_res_ok=0,1,0,2\nmake_res_err=1,1,-4,9\necho_opt_rows=2:0,1,1,2;1,0,0,0\nmake_opt_rows=2:0,1,1,2;1,0,0,0\necho_res_rows=2:0,1,1,2;1,0,7,9\nmake_res_rows=2:0,2,0,-3;1,1,7,4\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_library_exports_mixed_plain_enum_shaped_results_and_lists() {
    let temp = TempDir::new("library-mixed-plain-enum-results");
    let source = temp.path().join("owned_mixed_plain_enum_results.octo");
    fs::write(
        &source,
        r#"enum Wide:
    Empty
    Pair(Int, Bool)
    Triple(Bool, Int, Int)
    Quad(Int, Bool, Int, Bool)

enum Unit:
    A
    B

export "C" def echo_opt(x: Result[Option[Int], Int]) -> Result[Option[Int], Int]:
    return x

export "C" def make_opt_some() -> Result[Option[Bool], Int]:
    return Ok(Some(True))

export "C" def make_opt_none() -> Result[Option[Int], Int]:
    return Err(-7)

export "C" def echo_wide(x: Result[Wide, Bool]) -> Result[Wide, Bool]:
    return x

export "C" def make_int() -> Result[Int, Wide]:
    return Err(Wide.Quad(4, True, -5, False))

export "C" def make_int_ok() -> Result[Int, Wide]:
    return Ok(-9)

export "C" def echo_rows(xs: List[Result[Wide, Int]]) -> List[Result[Wide, Int]]:
    return xs

export "C" def make_rows() -> List[Result[Wide, Int]]:
    return [Ok(Wide.Triple(True, 6, 7)), Err(-3), Err(0)]

export "C" def echo_unit_rows(xs: List[Result[Unit, Int]]) -> List[Result[Unit, Int]]:
    return xs
"#,
    )
    .expect("write mixed plain/enum-shaped result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libmixedplainenumown.a");
    let llvm_archive = temp.path().join("libmixedplainenumllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CRes3 { outer: i64, a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CRes6 { outer: i64, a: i64, b: i64, c: i64, d: i64, e: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_opt(x: CRes3) -> CRes3;
    fn make_opt_some() -> CRes3;
    fn make_opt_none() -> CRes3;
    fn echo_wide(x: CRes6) -> CRes6;
    fn make_int() -> CRes6;
    fn make_int_ok() -> CRes6;
    fn echo_rows(xs: CList) -> CList;
    fn make_rows() -> CList;
    fn echo_unit_rows(xs: CList) -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn show3(v: CRes3) -> String { format!("{},{},{}", v.outer, v.a, v.b) }
fn show6(v: CRes6) -> String { format!("{},{},{},{},{},{}", v.outer, v.a, v.b, v.c, v.d, v.e) }
fn take_rows<T: Copy>(list: CList) -> Vec<T> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const T, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn rows_text<T: Copy>(rows: &[T], render: fn(T) -> String) -> String {
    format!(
        "{}:{}",
        rows.len(),
        rows.iter().map(|r| render(*r)).collect::<Vec<_>>().join(";")
    )
}
fn main() {
    unsafe {
        println!("opt_some={}", show3(echo_opt(CRes3 { outer: 0, a: 0, b: 5 })));
        println!("opt_none={}", show3(echo_opt(CRes3 { outer: 7, a: 1, b: 9 })));
        println!("opt_err={}", show3(echo_opt(CRes3 { outer: 9, a: 5, b: 99 })));
        println!("make_opt_some={}", show3(make_opt_some()));
        println!("make_opt_none={}", show3(make_opt_none()));
        println!("wide_quad={}", show6(echo_wide(CRes6 { outer: 0, a: 3, b: 4, c: 9, d: -5, e: 0 })));
        println!("wide_err={}", show6(echo_wide(CRes6 { outer: 5, a: 5, b: 9, c: 9, d: 9, e: 9 })));
        println!("make_int={}", show6(make_int()));
        println!("make_int_ok={}", show6(make_int_ok()));
        let ptr = octo_alloc(3 * std::mem::size_of::<CRes6>() as i64);
        (ptr as *mut CRes6).write(CRes6 { outer: 0, a: 2, b: 5, c: 6, d: 7, e: 99 });
        (ptr.add(std::mem::size_of::<CRes6>()) as *mut CRes6).write(CRes6 { outer: 1, a: -3, b: 99, c: 99, d: 99, e: 99 });
        (ptr.add(2 * std::mem::size_of::<CRes6>()) as *mut CRes6).write(CRes6 { outer: 1, a: 0, b: 0, c: 0, d: 0, e: 0 });
        let out = take_rows::<CRes6>(echo_rows(CList { ptr, len: 3 }));
        println!("echo_rows={}", rows_text(&out, show6));
        let out = take_rows::<CRes6>(make_rows());
        println!("make_rows={}", rows_text(&out, show6));
        let ptr = octo_alloc(3 * std::mem::size_of::<CRes3>() as i64);
        (ptr as *mut CRes3).write(CRes3 { outer: 0, a: 1, b: 99 });
        (ptr.add(std::mem::size_of::<CRes3>()) as *mut CRes3).write(CRes3 { outer: 1, a: 5, b: 99 });
        (ptr.add(2 * std::mem::size_of::<CRes3>()) as *mut CRes3).write(CRes3 { outer: 0, a: 9, b: 99 });
        let out = take_rows::<CRes3>(echo_unit_rows(CList { ptr, len: 3 }));
        println!("echo_unit_rows={}", rows_text(&out, show3));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write mixed plain/enum-shaped result host fixture");
    let owned_host = compile_host_exe(
        &host_source,
        &temp,
        "static=mixedplainenumown",
        "host-owned",
    );
    let llvm_host = compile_host_exe(
        &host_source,
        &temp,
        "static=mixedplainenumllvm",
        "host-llvm",
    );
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "opt_some=0,0,5\nopt_none=1,1,0\nopt_err=1,5,0\nmake_opt_some=0,0,1\nmake_opt_none=1,-7,0\nwide_quad=0,3,4,1,-5,0\nwide_err=1,1,0,0,0,0\nmake_int=1,3,4,1,-5,0\nmake_int_ok=0,-9,0,0,0,0\necho_rows=3:0,2,1,6,7,0;1,-3,0,0,0,0;1,0,0,0,0,0\nmake_rows=3:0,2,1,6,7,0;1,-3,0,0,0,0;1,0,0,0,0,0\necho_unit_rows=3:0,1,0;1,5,0;0,1,0\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_library_exports_nested_enum_shaped_compositions() {
    let temp = TempDir::new("library-nested-enum-compositions");
    let source = temp.path().join("owned_nested_enum_compositions.octo");
    fs::write(
        &source,
        r#"export "C" def echo_res_opt2(x: Result[Option[Option[Int]], Int]) -> Result[Option[Option[Int]], Int]:
    return x

export "C" def make_res_opt2_some() -> Result[Option[Option[Int]], Int]:
    return Ok(Some(Some(5)))

export "C" def make_res_opt2_none() -> Result[Option[Option[Int]], Int]:
    return Ok(Some(None))

export "C" def make_res_opt2_none2() -> Result[Option[Option[Int]], Int]:
    return Ok(None)

export "C" def make_res_opt2_err() -> Result[Option[Option[Int]], Int]:
    return Err(-7)

export "C" def echo_opt_res_opt(x: Option[Result[Option[Int], Int]]) -> Option[Result[Option[Int], Int]]:
    return x

export "C" def make_opt_res_ok() -> Option[Result[Option[Int], Int]]:
    return Some(Ok(Some(9)))

export "C" def make_opt_res_none(x: Int) -> Option[Result[Option[Int], Int]]:
    return Some(Ok(None))

export "C" def make_opt_res_err() -> Option[Result[Option[Int], Int]]:
    return Some(Err(-4))

export "C" def make_opt_res_none_outer() -> Option[Result[Option[Int], Int]]:
    return None

export "C" def echo_res_opt2_pair(x: Result[Option[Option[Int]], Option[Option[Bool]]]) -> Result[Option[Option[Int]], Option[Option[Bool]]]:
    return x

export "C" def make_res_opt2_pair_ok() -> Result[Option[Option[Int]], Option[Option[Bool]]]:
    return Ok(Some(Some(6)))

export "C" def make_res_opt2_pair_err() -> Result[Option[Option[Int]], Option[Option[Bool]]]:
    return Err(Some(Some(True)))

export "C" def echo_opt_over_res_opt2(x: Option[Result[Option[Option[Int]], Int]]) -> Option[Result[Option[Option[Int]], Int]]:
    return x

export "C" def make_opt_over_res_ok() -> Option[Result[Option[Option[Int]], Int]]:
    return Some(Ok(Some(Some(8))))

export "C" def make_opt_over_res_err() -> Option[Result[Option[Option[Int]], Int]]:
    return Some(Err(-2))

export "C" def make_opt_over_res_none() -> Option[Result[Option[Option[Int]], Int]]:
    return None

export "C" def echo_nested_res(x: Result[Result[Int, Bool], Option[Option[Int]]]) -> Result[Result[Int, Bool], Option[Option[Int]]]:
    return x

export "C" def make_nested_res_ok() -> Result[Result[Int, Bool], Option[Option[Int]]]:
    return Ok(Ok(3))

export "C" def make_nested_res_ok_err() -> Result[Result[Int, Bool], Option[Option[Int]]]:
    return Ok(Err(True))

export "C" def make_nested_res_err() -> Result[Result[Int, Bool], Option[Option[Int]]]:
    return Err(Some(Some(4)))

export "C" def echo_opt2_result(x: Option[Option[Result[Int, Bool]]]) -> Option[Option[Result[Int, Bool]]]:
    return x

export "C" def make_opt2_result_some() -> Option[Option[Result[Int, Bool]]]:
    return Some(Some(Ok(7)))

export "C" def make_opt2_result_some_err() -> Option[Option[Result[Int, Bool]]]:
    return Some(Some(Err(True)))

export "C" def make_opt2_result_inner_none() -> Option[Option[Result[Int, Bool]]]:
    return Some(None)

export "C" def make_opt2_result_none() -> Option[Option[Result[Int, Bool]]]:
    return None

export "C" def echo_res_opt2_bool(x: Result[Option[Option[Bool]], Bool]) -> Result[Option[Option[Bool]], Bool]:
    return x

export "C" def make_res_opt2_bool_ok() -> Result[Option[Option[Bool]], Bool]:
    return Ok(Some(Some(True)))

export "C" def make_res_opt2_bool_err_true() -> Result[Option[Option[Bool]], Bool]:
    return Err(True)

export "C" def make_res_opt2_bool_err_false() -> Result[Option[Option[Bool]], Bool]:
    return Err(False)

export "C" def echo_rows_res_opt2(xs: List[Result[Option[Option[Int]], Int]]) -> List[Result[Option[Option[Int]], Int]]:
    return xs

export "C" def make_rows_res_opt2() -> List[Result[Option[Option[Int]], Int]]:
    return [Ok(Some(Some(1))), Ok(None), Err(-5)]

export "C" def echo_rows_opt_res(xs: List[Option[Result[Option[Int], Int]]]) -> List[Option[Result[Option[Int], Int]]]:
    return xs

export "C" def make_rows_opt_res() -> List[Option[Result[Option[Int], Int]]]:
    return [Some(Ok(Some(2))), Some(Err(-6)), None]

export "C" def echo_rows_opt_over_res5(xs: List[Option[Result[Option[Option[Int]], Int]]]) -> List[Option[Result[Option[Option[Int]], Int]]]:
    return xs

export "C" def make_rows_opt_over_res5() -> List[Option[Result[Option[Option[Int]], Int]]]:
    return [Some(Ok(Some(Some(3)))), Some(Err(4)), None]

export "C" def echo_rows_opt2_result(xs: List[Option[Option[Result[Int, Bool]]]]) -> List[Option[Option[Result[Int, Bool]]]]:
    return xs

export "C" def make_rows_opt2_result() -> List[Option[Option[Result[Int, Bool]]]]:
    return [Some(Some(Ok(5))), Some(Some(Err(True))), Some(None), None]
"#,
    )
    .expect("write nested enum composition library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libnestedenumown.a");
    let llvm_archive = temp.path().join("libnestedenumllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct Res4 { outer: i64, a: i64, b: i64, c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct Res5 { outer: i64, a: i64, b: i64, c: i64, d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_res_opt2(x: Res4) -> Res4;
    fn make_res_opt2_some() -> Res4;
    fn make_res_opt2_none() -> Res4;
    fn make_res_opt2_none2() -> Res4;
    fn make_res_opt2_err() -> Res4;
    fn echo_opt_res_opt(x: Res4) -> Res4;
    fn make_opt_res_ok() -> Res4;
    fn make_opt_res_none(x: i64) -> Res4;
    fn make_opt_res_err() -> Res4;
    fn make_opt_res_none_outer() -> Res4;
    fn echo_res_opt2_pair(x: Res4) -> Res4;
    fn make_res_opt2_pair_ok() -> Res4;
    fn make_res_opt2_pair_err() -> Res4;
    fn echo_opt_over_res_opt2(x: Res5) -> Res5;
    fn make_opt_over_res_ok() -> Res5;
    fn make_opt_over_res_err() -> Res5;
    fn make_opt_over_res_none() -> Res5;
    fn echo_nested_res(x: Res4) -> Res4;
    fn make_nested_res_ok() -> Res4;
    fn make_nested_res_ok_err() -> Res4;
    fn make_nested_res_err() -> Res4;
    fn echo_opt2_result(x: Res4) -> Res4;
    fn make_opt2_result_some() -> Res4;
    fn make_opt2_result_some_err() -> Res4;
    fn make_opt2_result_inner_none() -> Res4;
    fn make_opt2_result_none() -> Res4;
    fn echo_res_opt2_bool(x: Res4) -> Res4;
    fn make_res_opt2_bool_ok() -> Res4;
    fn make_res_opt2_bool_err_true() -> Res4;
    fn make_res_opt2_bool_err_false() -> Res4;
    fn echo_rows_res_opt2(xs: CList) -> CList;
    fn make_rows_res_opt2() -> CList;
    fn echo_rows_opt_res(xs: CList) -> CList;
    fn make_rows_opt_res() -> CList;
    fn echo_rows_opt_over_res5(xs: CList) -> CList;
    fn make_rows_opt_over_res5() -> CList;
    fn echo_rows_opt2_result(xs: CList) -> CList;
    fn make_rows_opt2_result() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn show4(v: Res4) -> String { format!("{},{},{},{}", v.outer, v.a, v.b, v.c) }
fn show5(v: Res5) -> String { format!("{},{},{},{},{}", v.outer, v.a, v.b, v.c, v.d) }
fn take_rows<T: Copy>(list: CList) -> Vec<T> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const T, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn rows_text<T: Copy>(rows: &[T], render: fn(T) -> String) -> String {
    format!(
        "{}:{}",
        rows.len(),
        rows.iter().map(|r| render(*r)).collect::<Vec<_>>().join(";")
    )
}
fn make4(rows: &[Res4]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<Res4>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<Res4>()) as *mut Res4).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn make5(rows: &[Res5]) -> CList {
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<Res5>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<Res5>()) as *mut Res5).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
fn main() {
    unsafe {
        println!("echo_res_opt2={}", show4(echo_res_opt2(Res4 { outer: 0, a: 0, b: 0, c: 5 })));
        println!("echo_res_opt2_err={}", show4(echo_res_opt2(Res4 { outer: 4, a: 0, b: 1, c: 99 })));
        println!("echo_res_opt2_somenone={}", show4(echo_res_opt2(Res4 { outer: 0, a: 0, b: 1, c: 99 })));
        println!("echo_res_opt2_none={}", show4(echo_res_opt2(Res4 { outer: 0, a: 1, b: 0, c: 99 })));
        println!("make_res_opt2_some={}", show4(make_res_opt2_some()));
        println!("make_res_opt2_none={}", show4(make_res_opt2_none()));
        println!("make_res_opt2_none2={}", show4(make_res_opt2_none2()));
        println!("make_res_opt2_err={}", show4(make_res_opt2_err()));
        println!("echo_opt_res_opt={}", show4(echo_opt_res_opt(Res4 { outer: 0, a: 0, b: 0, c: 9 })));
        println!("echo_opt_res_opt_none={}", show4(echo_opt_res_opt(Res4 { outer: 0, a: 0, b: 1, c: 99 })));
        println!("echo_opt_res_opt_err={}", show4(echo_opt_res_opt(Res4 { outer: 0, a: 1, b: -4, c: 99 })));
        println!("echo_opt_res_opt_outer={}", show4(echo_opt_res_opt(Res4 { outer: 5, a: 9, b: 9, c: 9 })));
        println!("make_opt_res_ok={}", show4(make_opt_res_ok()));
        println!("make_opt_res_none={}", show4(make_opt_res_none(0)));
        println!("make_opt_res_err={}", show4(make_opt_res_err()));
        println!("make_opt_res_none_outer={}", show4(make_opt_res_none_outer()));
        println!("echo_res_opt2_pair={}", show4(echo_res_opt2_pair(Res4 { outer: 0, a: 0, b: 0, c: 6 })));
        println!("echo_res_opt2_pair_err={}", show4(echo_res_opt2_pair(Res4 { outer: 1, a: 0, b: 0, c: 1 })));
        println!("echo_res_opt2_pair_somenone={}", show4(echo_res_opt2_pair(Res4 { outer: 0, a: 0, b: 1, c: 99 })));
        println!("echo_res_opt2_pair_none={}", show4(echo_res_opt2_pair(Res4 { outer: 1, a: 1, b: 0, c: 99 })));
        println!("make_res_opt2_pair_ok={}", show4(make_res_opt2_pair_ok()));
        println!("make_res_opt2_pair_err={}", show4(make_res_opt2_pair_err()));
        println!("echo_opt_over_res_opt2={}", show5(echo_opt_over_res_opt2(Res5 { outer: 0, a: 0, b: 0, c: 0, d: 8 })));
        println!("echo_opt_over_res_opt2_err={}", show5(echo_opt_over_res_opt2(Res5 { outer: 0, a: 1, b: -2, c: 99, d: 99 })));
        println!("echo_opt_over_res_opt2_none={}", show5(echo_opt_over_res_opt2(Res5 { outer: 1, a: 9, b: 9, c: 9, d: 9 })));
        println!("echo_opt_over_res_opt2_norm={}", show5(echo_opt_over_res_opt2(Res5 { outer: 0, a: 9, b: 0, c: 1, d: 77 })));
        println!("make_opt_over_res_ok={}", show5(make_opt_over_res_ok()));
        println!("make_opt_over_res_err={}", show5(make_opt_over_res_err()));
        println!("make_opt_over_res_none={}", show5(make_opt_over_res_none()));
        println!("echo_nested_res={}", show4(echo_nested_res(Res4 { outer: 0, a: 0, b: 3, c: 99 })));
        println!("echo_nested_res_okerr={}", show4(echo_nested_res(Res4 { outer: 0, a: 1, b: 1, c: 99 })));
        println!("echo_nested_res_err={}", show4(echo_nested_res(Res4 { outer: 1, a: 0, b: 0, c: 4 })));
        println!("echo_nested_res_errnone={}", show4(echo_nested_res(Res4 { outer: 1, a: 0, b: 1, c: 99 })));
        println!("make_nested_res_ok={}", show4(make_nested_res_ok()));
        println!("make_nested_res_ok_err={}", show4(make_nested_res_ok_err()));
        println!("make_nested_res_err={}", show4(make_nested_res_err()));
        println!("echo_opt2_result={}", show4(echo_opt2_result(Res4 { outer: 0, a: 0, b: 0, c: 7 })));
        println!("echo_opt2_result_err={}", show4(echo_opt2_result(Res4 { outer: 0, a: 0, b: 1, c: 1 })));
        println!("echo_opt2_result_inner_none={}", show4(echo_opt2_result(Res4 { outer: 0, a: 1, b: 99, c: 99 })));
        println!("echo_opt2_result_none={}", show4(echo_opt2_result(Res4 { outer: 1, a: 9, b: 9, c: 9 })));
        println!("echo_opt2_result_norm={}", show4(echo_opt2_result(Res4 { outer: 0, a: 9, b: 7, c: 5 })));
        println!("make_opt2_result_some={}", show4(make_opt2_result_some()));
        println!("make_opt2_result_some_err={}", show4(make_opt2_result_some_err()));
        println!("make_opt2_result_inner_none={}", show4(make_opt2_result_inner_none()));
        println!("make_opt2_result_none={}", show4(make_opt2_result_none()));
        println!("echo_res_opt2_bool={}", show4(echo_res_opt2_bool(Res4 { outer: 0, a: 0, b: 0, c: 1 })));
        println!("echo_res_opt2_bool_err={}", show4(echo_res_opt2_bool(Res4 { outer: 1, a: 1, b: 9, c: 9 })));
        println!("echo_res_opt2_bool_err_false={}", show4(echo_res_opt2_bool(Res4 { outer: 1, a: 0, b: 9, c: 9 })));
        println!("make_res_opt2_bool_ok={}", show4(make_res_opt2_bool_ok()));
        println!("make_res_opt2_bool_err_true={}", show4(make_res_opt2_bool_err_true()));
        println!("make_res_opt2_bool_err_false={}", show4(make_res_opt2_bool_err_false()));
        let rows = [Res4 { outer: 0, a: 0, b: 0, c: 5 }, Res4 { outer: 0, a: 0, b: 1, c: 99 }, Res4 { outer: 1, a: -7, b: 99, c: 99 }];
        let out = take_rows::<Res4>(echo_rows_res_opt2(make4(&rows)));
        println!("echo_rows_res_opt2={}", rows_text(&out, show4));
        let out = take_rows::<Res4>(make_rows_res_opt2());
        println!("make_rows_res_opt2={}", rows_text(&out, show4));
        let rows = [Res4 { outer: 0, a: 0, b: 0, c: 2 }, Res4 { outer: 0, a: 1, b: -6, c: 99 }, Res4 { outer: 7, a: 9, b: 9, c: 9 }];
        let out = take_rows::<Res4>(echo_rows_opt_res(make4(&rows)));
        println!("echo_rows_opt_res={}", rows_text(&out, show4));
        let out = take_rows::<Res4>(make_rows_opt_res());
        println!("make_rows_opt_res={}", rows_text(&out, show4));
        let rows = [Res5 { outer: 0, a: 0, b: 0, c: 0, d: 8 }, Res5 { outer: 0, a: 1, b: -2, c: 99, d: 99 }, Res5 { outer: 9, a: 9, b: 9, c: 9, d: 9 }];
        let out = take_rows::<Res5>(echo_rows_opt_over_res5(make5(&rows)));
        println!("echo_rows_opt_over_res5={}", rows_text(&out, show5));
        let out = take_rows::<Res5>(make_rows_opt_over_res5());
        println!("make_rows_opt_over_res5={}", rows_text(&out, show5));
        let rows = [Res4 { outer: 0, a: 0, b: 0, c: 5 }, Res4 { outer: 0, a: 0, b: 1, c: 1 }, Res4 { outer: 0, a: 1, b: 0, c: 0 }, Res4 { outer: 1, a: 0, b: 0, c: 0 }];
        let out = take_rows::<Res4>(echo_rows_opt2_result(make4(&rows)));
        println!("echo_rows_opt2_result={}", rows_text(&out, show4));
        let out = take_rows::<Res4>(make_rows_opt2_result());
        println!("make_rows_opt2_result={}", rows_text(&out, show4));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write nested enum composition host fixture");
    let owned_host = compile_host_exe(&host_source, &temp, "static=nestedenumown", "host-owned");
    let llvm_host = compile_host_exe(&host_source, &temp, "static=nestedenumllvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = concat!(
        "echo_res_opt2=0,0,0,5\n",
        "echo_res_opt2_err=1,0,0,0\n",
        "echo_res_opt2_somenone=0,0,1,0\n",
        "echo_res_opt2_none=0,1,0,0\n",
        "make_res_opt2_some=0,0,0,5\n",
        "make_res_opt2_none=0,0,1,0\n",
        "make_res_opt2_none2=0,1,0,0\n",
        "make_res_opt2_err=1,-7,0,0\n",
        "echo_opt_res_opt=0,0,0,9\n",
        "echo_opt_res_opt_none=0,0,1,0\n",
        "echo_opt_res_opt_err=0,1,-4,0\n",
        "echo_opt_res_opt_outer=1,0,0,0\n",
        "make_opt_res_ok=0,0,0,9\n",
        "make_opt_res_none=0,0,1,0\n",
        "make_opt_res_err=0,1,-4,0\n",
        "make_opt_res_none_outer=1,0,0,0\n",
        "echo_res_opt2_pair=0,0,0,6\n",
        "echo_res_opt2_pair_err=1,0,0,1\n",
        "echo_res_opt2_pair_somenone=0,0,1,0\n",
        "echo_res_opt2_pair_none=1,1,0,0\n",
        "make_res_opt2_pair_ok=0,0,0,6\n",
        "make_res_opt2_pair_err=1,0,0,1\n",
        "echo_opt_over_res_opt2=0,0,0,0,8\n",
        "echo_opt_over_res_opt2_err=0,1,-2,0,0\n",
        "echo_opt_over_res_opt2_none=1,0,0,0,0\n",
        "echo_opt_over_res_opt2_norm=0,1,0,0,0\n",
        "make_opt_over_res_ok=0,0,0,0,8\n",
        "make_opt_over_res_err=0,1,-2,0,0\n",
        "make_opt_over_res_none=1,0,0,0,0\n",
        "echo_nested_res=0,0,3,0\n",
        "echo_nested_res_okerr=0,1,1,0\n",
        "echo_nested_res_err=1,0,0,4\n",
        "echo_nested_res_errnone=1,0,1,0\n",
        "make_nested_res_ok=0,0,3,0\n",
        "make_nested_res_ok_err=0,1,1,0\n",
        "make_nested_res_err=1,0,0,4\n",
        "echo_opt2_result=0,0,0,7\n",
        "echo_opt2_result_err=0,0,1,1\n",
        "echo_opt2_result_inner_none=0,1,0,0\n",
        "echo_opt2_result_none=1,0,0,0\n",
        "echo_opt2_result_norm=0,1,0,0\n",
        "make_opt2_result_some=0,0,0,7\n",
        "make_opt2_result_some_err=0,0,1,1\n",
        "make_opt2_result_inner_none=0,1,0,0\n",
        "make_opt2_result_none=1,0,0,0\n",
        "echo_res_opt2_bool=0,0,0,1\n",
        "echo_res_opt2_bool_err=1,1,0,0\n",
        "echo_res_opt2_bool_err_false=1,0,0,0\n",
        "make_res_opt2_bool_ok=0,0,0,1\n",
        "make_res_opt2_bool_err_true=1,1,0,0\n",
        "make_res_opt2_bool_err_false=1,0,0,0\n",
        "echo_rows_res_opt2=3:0,0,0,5;0,0,1,0;1,-7,0,0\n",
        "make_rows_res_opt2=3:0,0,0,1;0,1,0,0;1,-5,0,0\n",
        "echo_rows_opt_res=3:0,0,0,2;0,1,-6,0;1,0,0,0\n",
        "make_rows_opt_res=3:0,0,0,2;0,1,-6,0;1,0,0,0\n",
        "echo_rows_opt_over_res5=3:0,0,0,0,8;0,1,-2,0,0;1,0,0,0,0\n",
        "make_rows_opt_over_res5=3:0,0,0,0,3;0,1,4,0,0;1,0,0,0,0\n",
        "echo_rows_opt2_result=4:0,0,0,5;0,0,1,1;0,1,0,0;1,0,0,0\n",
        "make_rows_opt2_result=4:0,0,0,5;0,0,1,1;0,1,0,0;1,0,0,0\n",
    );
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}

#[test]
fn owned_extern_c_nested_enum_shaped_compositions_match_llvm() {
    let temp = TempDir::new("extern-nested-enum-compositions");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct Res4 { pub outer: i64, pub a: i64, pub b: i64, pub c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Res5 { pub outer: i64, pub a: i64, pub b: i64, pub c: i64, pub d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_opt2_make_some() -> Res4 { Res4 { outer: 0, a: 0, b: 0, c: 5 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_opt2_make_none() -> Res4 { Res4 { outer: 0, a: 0, b: 1, c: 99 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_opt2_make_err() -> Res4 { Res4 { outer: 7, a: -7, b: 99, c: 99 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_opt2_echo(x: Res4) -> Res4 { x }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_res_make_ok() -> Res4 { Res4 { outer: 0, a: 0, b: 0, c: 9 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_res_make_noneinner() -> Res4 { Res4 { outer: 0, a: 0, b: 1, c: 99 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_res_make_err() -> Res4 { Res4 { outer: 0, a: 1, b: -4, c: 99 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_res_make_none() -> Res4 { Res4 { outer: 5, a: 9, b: 9, c: 9 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_res_echo(x: Res4) -> Res4 { x }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_over_res_make_ok() -> Res5 {
    Res5 { outer: 0, a: 0, b: 0, c: 0, d: 8 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_over_res_make_err() -> Res5 {
    Res5 { outer: 0, a: 1, b: -2, c: 99, d: 99 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_over_res_make_none() -> Res5 {
    Res5 { outer: 1, a: 9, b: 9, c: 9, d: 9 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_res_make_okerr() -> Res4 { Res4 { outer: 0, a: 1, b: 1, c: 99 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_res_echo(x: Res4) -> Res4 { x }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt2_result_make() -> Res4 { Res4 { outer: 0, a: 0, b: 1, c: 1 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt2_result_echo(x: Res4) -> Res4 { x }
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_opt2_bool_make_err() -> Res4 { Res4 { outer: 9, a: 1, b: 9, c: 9 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_opt2_bool_make_true_ok() -> Res4 {
    Res4 { outer: 0, a: 0, b: 0, c: 1 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_make() -> CList {
    let rows = [
        Res4 { outer: 0, a: 0, b: 0, c: 1 },
        Res4 { outer: 0, a: 1, b: 0, c: 0 },
        Res4 { outer: 1, a: -5, b: 99, c: 99 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<Res4>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<Res4>()) as *mut Res4).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_echo(list: CList) -> CList {
    let count = list.len as usize;
    let ptr = unsafe { octo_alloc((count * std::mem::size_of::<Res4>()) as i64) };
    for index in 0..count {
        let row = unsafe {
            std::ptr::read((list.ptr as *const Res4).add(index))
        };
        unsafe { (ptr.add(index * std::mem::size_of::<Res4>()) as *mut Res4).write(row) };
    }
    CList { ptr, len: list.len }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_opt_res_make() -> CList {
    let rows = [
        Res4 { outer: 0, a: 0, b: 0, c: 2 },
        Res4 { outer: 0, a: 1, b: -6, c: 99 },
        Res4 { outer: 5, a: 9, b: 9, c: 9 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<Res4>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<Res4>()) as *mut Res4).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
"#,
    )
    .expect("write nested enum composition bridge");
    let bridge = temp.path().join("libocto_nested_enum_bridge.so");
    compile_bridge_cdylib(&bridge_source, &bridge);
    let source = temp.path().join("extern_nested_enum_compositions.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_res_opt2_make_some() -> Result[Option[Option[Int]], Int]
    def rs_res_opt2_make_none() -> Result[Option[Option[Int]], Int]
    def rs_res_opt2_make_err() -> Result[Option[Option[Int]], Int]
    def rs_res_opt2_echo(x: Result[Option[Option[Int]], Int]) -> Result[Option[Option[Int]], Int]
    def rs_opt_res_make_ok() -> Option[Result[Option[Int], Int]]
    def rs_opt_res_make_noneinner() -> Option[Result[Option[Int], Int]]
    def rs_opt_res_make_err() -> Option[Result[Option[Int], Int]]
    def rs_opt_res_make_none() -> Option[Result[Option[Int], Int]]
    def rs_opt_res_echo(x: Option[Result[Option[Int], Int]]) -> Option[Result[Option[Int], Int]]
    def rs_opt_over_res_make_ok() -> Option[Result[Option[Option[Int]], Int]]
    def rs_opt_over_res_make_err() -> Option[Result[Option[Option[Int]], Int]]
    def rs_opt_over_res_make_none() -> Option[Result[Option[Option[Int]], Int]]
    def rs_nested_res_make_okerr() -> Result[Result[Int, Bool], Option[Option[Int]]]
    def rs_nested_res_echo(x: Result[Result[Int, Bool], Option[Option[Int]]]) -> Result[Result[Int, Bool], Option[Option[Int]]]
    def rs_opt2_result_make() -> Option[Option[Result[Int, Bool]]]
    def rs_opt2_result_echo(x: Option[Option[Result[Int, Bool]]]) -> Option[Option[Result[Int, Bool]]]
    def rs_res_opt2_bool_make_err() -> Result[Option[Option[Bool]], Bool]
    def rs_res_opt2_bool_make_true_ok() -> Result[Option[Option[Bool]], Bool]
    def rs_rows_make() -> List[Result[Option[Option[Int]], Int]]
    def rs_rows_echo(xs: List[Result[Option[Option[Int]], Int]]) -> List[Result[Option[Option[Int]], Int]]
    def rs_rows_opt_res_make() -> List[Option[Result[Option[Int], Int]]]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def show_res_opt2(r: Result[Option[Option[Int]], Int]):
    match r:
        case Ok(o):
            match o:
                case Some(inner):
                    match inner:
                        case Some(v):
                            print(0)
                            print(0)
                            print(0)
                            print(v)
                        case None:
                            print(0)
                            print(0)
                            print(1)
                            print(0)
                case None:
                    print(0)
                    print(1)
                    print(0)
                    print(0)
        case Err(e):
            print(1)
            print(e)
            print(0)
            print(0)

def show_opt_res(r: Option[Result[Option[Int], Int]]):
    match r:
        case Some(inner):
            match inner:
                case Ok(o):
                    match o:
                        case Some(v):
                            print(0)
                            print(0)
                            print(0)
                            print(v)
                        case None:
                            print(0)
                            print(0)
                            print(1)
                            print(0)
                case Err(e):
                    print(0)
                    print(1)
                    print(e)
                    print(0)
        case None:
            print(1)
            print(0)
            print(0)
            print(0)

def show_opt_over_res(r: Option[Result[Option[Option[Int]], Int]]):
    match r:
        case Some(inner):
            match inner:
                case Ok(o):
                    match o:
                        case Some(deep):
                            match deep:
                                case Some(v):
                                    print(0)
                                    print(0)
                                    print(0)
                                    print(0)
                                    print(v)
                                case None:
                                    print(0)
                                    print(0)
                                    print(0)
                                    print(1)
                                    print(0)
                        case None:
                            print(0)
                            print(0)
                            print(1)
                            print(0)
                            print(0)
                case Err(e):
                    print(0)
                    print(1)
                    print(e)
                    print(0)
                    print(0)
        case None:
            print(1)
            print(0)
            print(0)
            print(0)
            print(0)

def show_nested_res(r: Result[Result[Int, Bool], Option[Option[Int]]]):
    match r:
        case Ok(inner):
            match inner:
                case Ok(v):
                    print(0)
                    print(0)
                    print(v)
                    print(0)
                case Err(b):
                    print(0)
                    print(1)
                    print(bit(b))
                    print(0)
        case Err(o):
            match o:
                case Some(deep):
                    match deep:
                        case Some(v):
                            print(1)
                            print(0)
                            print(0)
                            print(v)
                        case None:
                            print(1)
                            print(0)
                            print(1)
                            print(0)
                case None:
                    print(1)
                    print(1)
                    print(0)
                    print(0)

def show_opt2_result(r: Option[Option[Result[Int, Bool]]]):
    match r:
        case Some(inner):
            match inner:
                case Some(res):
                    match res:
                        case Ok(v):
                            print(0)
                            print(0)
                            print(0)
                            print(v)
                        case Err(b):
                            print(0)
                            print(0)
                            print(1)
                            print(bit(b))
                case None:
                    print(0)
                    print(1)
                    print(0)
                    print(0)
        case None:
            print(1)
            print(0)
            print(0)
            print(0)

def show_res_opt2_bool(r: Result[Option[Option[Bool]], Bool]):
    match r:
        case Ok(o):
            match o:
                case Some(inner):
                    match inner:
                        case Some(b):
                            print(0)
                            print(0)
                            print(0)
                            print(bit(b))
                        case None:
                            print(0)
                            print(0)
                            print(1)
                            print(0)
                case None:
                    print(0)
                    print(1)
                    print(0)
                    print(0)
        case Err(b):
            print(1)
            print(bit(b))
            print(0)
            print(0)

def main():
    show_res_opt2(rs_res_opt2_make_some())
    show_res_opt2(rs_res_opt2_make_none())
    show_res_opt2(rs_res_opt2_make_err())
    show_res_opt2(rs_res_opt2_echo(Ok(Some(Some(9)))))
    show_res_opt2(rs_res_opt2_echo(Err(-4)))
    show_opt_res(rs_opt_res_make_ok())
    show_opt_res(rs_opt_res_make_noneinner())
    show_opt_res(rs_opt_res_make_err())
    show_opt_res(rs_opt_res_make_none())
    show_opt_res(rs_opt_res_echo(Some(Ok(Some(3)))))
    show_opt_res(rs_opt_res_echo(None))
    show_opt_over_res(rs_opt_over_res_make_ok())
    show_opt_over_res(rs_opt_over_res_make_err())
    show_opt_over_res(rs_opt_over_res_make_none())
    show_nested_res(rs_nested_res_make_okerr())
    show_nested_res(rs_nested_res_echo(Err(Some(Some(6)))))
    show_opt2_result(rs_opt2_result_make())
    show_opt2_result(rs_opt2_result_echo(Some(Some(Ok(7)))))
    show_res_opt2_bool(rs_res_opt2_bool_make_err())
    show_res_opt2_bool(rs_res_opt2_bool_make_true_ok())
    rows: List[Result[Option[Option[Int]], Int]] = rs_rows_make()
    for i in 0..len(rows):
        show_res_opt2(rows[i])
    echoed: List[Result[Option[Option[Int]], Int]] = rs_rows_echo(rows)
    for i in 0..len(echoed):
        show_res_opt2(echoed[i])
    opt_rows: List[Option[Result[Option[Int], Int]]] = rs_rows_opt_res_make()
    for i in 0..len(opt_rows):
        show_opt_res(opt_rows[i])
"#,
    )
    .expect("write extern nested enum composition fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = concat!(
        "0\n0\n0\n5\n",
        "0\n0\n1\n0\n",
        "1\n-7\n0\n0\n",
        "0\n0\n0\n9\n",
        "1\n-4\n0\n0\n",
        "0\n0\n0\n9\n",
        "0\n0\n1\n0\n",
        "0\n1\n-4\n0\n",
        "1\n0\n0\n0\n",
        "0\n0\n0\n3\n",
        "1\n0\n0\n0\n",
        "0\n0\n0\n0\n8\n",
        "0\n1\n-2\n0\n0\n",
        "1\n0\n0\n0\n0\n",
        "0\n1\n1\n0\n",
        "1\n0\n0\n6\n",
        "0\n0\n1\n1\n",
        "0\n0\n0\n7\n",
        "1\n1\n0\n0\n",
        "0\n0\n0\n1\n",
        "0\n0\n0\n1\n",
        "0\n1\n0\n0\n",
        "1\n-5\n0\n0\n",
        "0\n0\n0\n1\n",
        "0\n1\n0\n0\n",
        "1\n-5\n0\n0\n",
        "0\n0\n0\n2\n",
        "0\n1\n-6\n0\n",
        "1\n0\n0\n0\n",
    );
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_extern_c_mixed_plain_enum_shaped_results_match_llvm() {
    let temp = TempDir::new("extern-mixed-plain-enum-results");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CRes3 { pub outer: i64, pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CRes6 { pub outer: i64, pub a: i64, pub b: i64, pub c: i64, pub d: i64, pub e: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_make_ok() -> CRes3 { CRes3 { outer: 0, a: 0, b: 5 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_make_none() -> CRes3 { CRes3 { outer: 0, a: 1, b: 99 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_make_err() -> CRes3 { CRes3 { outer: 7, a: -7, b: 99 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_echo(x: CRes3) -> CRes3 { x }
#[unsafe(no_mangle)]
pub extern "C" fn rs_wide_make() -> CRes6 {
    CRes6 { outer: 5, a: 3, b: 4, c: 9, d: -5, e: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_int_make() -> CRes6 {
    CRes6 { outer: 0, a: -9, b: 99, c: 99, d: 99, e: 99 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_int_wide_make() -> CRes6 {
    CRes6 { outer: 5, a: 3, b: 4, c: 9, d: -5, e: 0 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_wide_echo(x: CRes6) -> CRes6 { x }
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_make() -> CList {
    let rows = [
        CRes6 { outer: 0, a: 2, b: 0, c: 0, d: 0, e: 0 },
        CRes6 { outer: 1, a: 3, b: 6, c: 1, d: -3, e: 0 },
        CRes6 { outer: 1, a: 0, b: 0, c: 0, d: 0, e: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CRes6>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<CRes6>()) as *mut CRes6).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
"#,
    )
    .expect("write mixed plain/enum-shaped result bridge");
    let bridge = temp.path().join("libocto_mixed_plain_enum_bridge.so");
    compile_bridge_cdylib(&bridge_source, &bridge);
    let source = temp.path().join("extern_mixed_plain_enum_results.octo");
    fs::write(
        &source,
        r#"enum Wide:
    Empty
    Pair(Int, Bool)
    Triple(Bool, Int, Int)
    Quad(Int, Bool, Int, Bool)

extern "C":
    def rs_opt_make_ok() -> Result[Option[Int], Int]
    def rs_opt_make_none() -> Result[Option[Int], Int]
    def rs_opt_make_err() -> Result[Option[Int], Int]
    def rs_opt_echo(x: Result[Option[Int], Int]) -> Result[Option[Int], Int]
    def rs_wide_make() -> Result[Wide, Bool]
    def rs_int_make() -> Result[Int, Wide]
    def rs_int_wide_make() -> Result[Int, Wide]
    def rs_wide_echo(x: Result[Wide, Bool]) -> Result[Wide, Bool]
    def rs_rows_make() -> List[Result[Int, Wide]]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def show_optres(r: Result[Option[Int], Int]):
    match r:
        case Ok(o):
            match o:
                case Some(v):
                    print(0)
                    print(0)
                    print(v)
                case None:
                    print(0)
                    print(1)
                    print(0)
        case Err(e):
            print(1)
            print(e)

def show_wide_result(r: Result[Wide, Bool]):
    match r:
        case Ok(w):
            print(0)
            match w:
                case Wide.Empty:
                    print(0)
                    print(0)
                    print(0)
                    print(0)
                    print(0)
                case Wide.Pair(a, b):
                    print(1)
                    print(a)
                    print(bit(b))
                    print(0)
                    print(0)
                case Wide.Triple(a, b, c):
                    print(2)
                    print(bit(a))
                    print(b)
                    print(c)
                    print(0)
                case Wide.Quad(a, b, c, d):
                    print(3)
                    print(a)
                    print(bit(b))
                    print(c)
                    print(bit(d))
        case Err(b):
            print(1)
            print(bit(b))

def show_int_wide(r: Result[Int, Wide]):
    match r:
        case Ok(v):
            print(0)
            print(v)
        case Err(w):
            print(1)
            match w:
                case Wide.Empty:
                    print(0)
                    print(0)
                    print(0)
                    print(0)
                    print(0)
                case Wide.Pair(a, b):
                    print(1)
                    print(a)
                    print(bit(b))
                    print(0)
                    print(0)
                case Wide.Triple(a, b, c):
                    print(2)
                    print(bit(a))
                    print(b)
                    print(c)
                    print(0)
                case Wide.Quad(a, b, c, d):
                    print(3)
                    print(a)
                    print(bit(b))
                    print(c)
                    print(bit(d))

def main():
    show_optres(rs_opt_make_ok())
    show_optres(rs_opt_make_none())
    show_optres(rs_opt_make_err())
    show_optres(rs_opt_echo(Ok(Some(9))))
    show_optres(rs_opt_echo(Err(-4)))
    show_wide_result(rs_wide_make())
    show_wide_result(rs_wide_echo(Ok(Wide.Quad(4, True, -5, False))))
    show_int_wide(rs_int_make())
    show_int_wide(rs_int_wide_make())
    rows: List[Result[Int, Wide]] = rs_rows_make()
    for i in 0..len(rows):
        show_int_wide(rows[i])
"#,
    )
    .expect("write extern mixed plain/enum-shaped result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "0\n0\n5\n0\n1\n0\n1\n-7\n0\n0\n9\n1\n-4\n1\n1\n0\n3\n4\n1\n-5\n0\n0\n-9\n1\n3\n4\n1\n-5\n0\n0\n2\n1\n3\n6\n1\n-3\n0\n1\n0\n0\n0\n0\n0\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_extern_c_nested_scalar_tuples_match_llvm() {
    let temp = TempDir::new("extern-nested-scalar-tuples");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct Nested3 { pub w0: i64, pub w1: i64, pub w2: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Nested4 { pub w0: i64, pub w1: i64, pub w2: i64, pub w3: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptNested3 { pub outer: i64, pub w0: i64, pub w1: i64, pub w2: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResNested33 { pub outer: i64, pub w0: i64, pub w1: i64, pub w2: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_make() -> Nested4 {
    Nested4 { w0: 5, w1: 7, w2: 0, w3: 9 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_echo(x: Nested3) -> Nested3 {
    Nested3 { w0: x.w0 + 1, w1: x.w1, w2: x.w2 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_rows_make() -> CList {
    let rows = [
        Nested3 { w0: 3, w1: 7, w2: -2 },
        Nested3 { w0: 4, w1: 0, w2: 8 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<Nested3>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<Nested3>()) as *mut Nested3).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_opt_make() -> OptNested3 {
    OptNested3 { outer: 0, w0: 7, w1: 9, w2: -3 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_opt_none() -> OptNested3 {
    OptNested3 { outer: 4, w0: 7, w1: 9, w2: -3 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_opt_echo(x: OptNested3) -> OptNested3 {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_res_ok() -> ResNested33 {
    ResNested33 { outer: 0, w0: 1, w1: 7, w2: 2 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_res_err() -> ResNested33 {
    ResNested33 { outer: 5, w0: 0, w1: 7, w2: 9 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_res_echo(x: ResNested33) -> ResNested33 {
    x
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_opt_rows_make() -> CList {
    let rows = [
        OptNested3 { outer: 0, w0: 1, w1: 7, w2: 2 },
        OptNested3 { outer: 1, w0: 9, w1: 9, w2: 9 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<OptNested3>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<OptNested3>()) as *mut OptNested3).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_nested_res_rows_make() -> CList {
    let rows = [
        ResNested33 { outer: 0, w0: 1, w1: 7, w2: 2 },
        ResNested33 { outer: 5, w0: 0, w1: 7, w2: 9 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<ResNested33>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<ResNested33>()) as *mut ResNested33).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
"#,
    )
    .expect("write nested scalar tuple bridge");
    let bridge = temp.path().join("libocto_nested_bridge.so");
    compile_bridge_cdylib(&bridge_source, &bridge);
    let source = temp.path().join("extern_nested_scalar_tuples.octo");
    fs::write(
        &source,
        r#"extern "C":
    def rs_nested_make() -> ((Int, Bool), (Bool, Int))
    def rs_nested_echo(x: (Int, (Bool, Int))) -> (Int, (Bool, Int))
    def rs_nested_rows_make() -> List[(Int, (Bool, Int))]
    def rs_nested_opt_make() -> Option[(Int, (Bool, Int))]
    def rs_nested_opt_none() -> Option[(Int, (Bool, Int))]
    def rs_nested_opt_echo(x: Option[(Int, (Bool, Int))]) -> Option[(Int, (Bool, Int))]
    def rs_nested_res_ok() -> Result[(Int, (Bool, Int)), ((Bool, Int), Int)]
    def rs_nested_res_err() -> Result[(Int, (Bool, Int)), ((Bool, Int), Int)]
    def rs_nested_res_echo(x: Result[(Int, (Bool, Int)), ((Bool, Int), Int)]) -> Result[(Int, (Bool, Int)), ((Bool, Int), Int)]
    def rs_nested_opt_rows_make() -> List[Option[(Int, (Bool, Int))]]
    def rs_nested_res_rows_make() -> List[Result[(Int, (Bool, Int)), ((Bool, Int), Int)]]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def show_nested(x: (Int, (Bool, Int))):
    print(x.0)
    print(bit(x.1.0))
    print(x.1.1)

def show_nested_outer(x: ((Int, Bool), (Bool, Int))):
    print(x.0.0)
    print(bit(x.0.1))
    print(bit(x.1.0))
    print(x.1.1)

def show_opt(o: Option[(Int, (Bool, Int))]):
    match o:
        case Some(v):
            print(0)
            show_nested(v)
        case None:
            print(1)
            print(0)
            print(0)
            print(0)

def show_res(r: Result[(Int, (Bool, Int)), ((Bool, Int), Int)]):
    match r:
        case Ok(v):
            print(0)
            show_nested(v)
        case Err(e):
            print(1)
            print(bit(e.0.0))
            print(e.0.1)
            print(e.1)

def main():
    show_nested_outer(rs_nested_make())
    show_nested(rs_nested_echo((9, (True, -2))))
    rows: List[(Int, (Bool, Int))] = rs_nested_rows_make()
    for i in 0..len(rows):
        show_nested(rows[i])
    show_opt(rs_nested_opt_make())
    show_opt(rs_nested_opt_none())
    show_opt(rs_nested_opt_echo(Some((7, (True, 2)))))
    show_res(rs_nested_res_ok())
    show_res(rs_nested_res_err())
    show_res(rs_nested_res_echo(Err(((True, -4), 9))))
    opt_rows: List[Option[(Int, (Bool, Int))]] = rs_nested_opt_rows_make()
    for i in 0..len(opt_rows):
        show_opt(opt_rows[i])
    res_rows: List[Result[(Int, (Bool, Int)), ((Bool, Int), Int)]] = rs_nested_res_rows_make()
    for i in 0..len(res_rows):
        show_res(res_rows[i])
"#,
    )
    .expect("write extern nested scalar tuple fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "5\n1\n0\n9\n10\n1\n-2\n3\n1\n-2\n4\n0\n8\n0\n7\n1\n-3\n1\n0\n0\n0\n0\n7\n1\n2\n0\n1\n1\n2\n1\n0\n7\n9\n1\n1\n-4\n9\n0\n1\n1\n2\n1\n0\n0\n0\n0\n1\n1\n2\n1\n0\n7\n9\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_affine_tuples_options_and_results() {
    let temp = TempDir::new("library-affine-tuples");
    let source = temp.path().join("owned_affine_tuples.octo");
    fs::write(
        &source,
        r###"export "C" def echo_pair(p: (Int, Str)) -> (Int, Str):
    return p

export "C" def echo_nested(p: (Bool, (Str, Int))) -> (Bool, (Str, Int)):
    return p

export "C" def make_pair(n: Int, s: Str) -> (Int, Str):
    return (n, s + "!")

export "C" def make_lit() -> (Int, Str):
    return (5, "lit")

export "C" def make_nested(flag: Bool, s: Str) -> (Bool, (Str, Int)):
    return (flag, (s + "n", 9))

export "C" def echo_opt(p: Option[(Int, Str)]) -> Option[(Int, Str)]:
    return p

export "C" def make_opt(n: Int, s: Str) -> Option[(Int, Str)]:
    if n < 0:
        none: Option[(Int, Str)] = None
        return none
    return Some((n, s + "o"))

export "C" def make_opt_lit() -> Option[(Int, Str)]:
    return Some((7, "ol"))

export "C" def echo_res(p: Result[(Int, Str), (Bool, Str)]) -> Result[(Int, Str), (Bool, Str)]:
    return p

export "C" def make_res(ok: Bool, n: Int, s: Str) -> Result[(Int, Str), (Bool, Str)]:
    if ok:
        return Ok((n, s + "k"))
    return Err((True, s + "e"))

export "C" def echo_res_mixed(p: Result[(Int, Str), (Bool, Int)]) -> Result[(Int, Str), (Bool, Int)]:
    return p

export "C" def make_res_ok(n: Int, s: Str) -> Result[(Int, Str), (Bool, Int)]:
    return Ok((n, s + "m"))

export "C" def make_res_err(n: Int, s: Str) -> Result[(Int, Str), (Bool, Int)]:
    return Err((False, n))

export "C" def echo_res_wide(p: Result[(Int, Str), (Str, Bool, Int)]) -> Result[(Int, Str), (Str, Bool, Int)]:
    return p

export "C" def make_res_wide_ok(n: Int, s: Str) -> Result[(Int, Str), (Str, Bool, Int)]:
    return Ok((n, s + "w"))

export "C" def make_res_wide_err(flag: Bool, n: Int, s: Str) -> Result[(Int, Str), (Str, Bool, Int)]:
    return Err((s + "W", flag, n))

export "C" def echo_list(xs: List[(Int, Str)]) -> List[(Int, Str)]:
    return xs

export "C" def make_list() -> List[(Int, Str)]:
    return [(1, "a" + "b"), (2, "lit")]

export "C" def echo_opt_rows(xs: List[Option[(Int, Str)]]) -> List[Option[(Int, Str)]]:
    return xs

export "C" def make_opt_rows() -> List[Option[(Int, Str)]]:
    none_row: Option[(Int, Str)] = None
    return [Some((3, "c" + "d")), none_row, Some((4, "lit"))]

export "C" def echo_res_rows(xs: List[Result[(Int, Str), (Bool, Str)]]) -> List[Result[(Int, Str), (Bool, Str)]]:
    return xs

export "C" def make_res_rows() -> List[Result[(Int, Str), (Bool, Str)]]:
    return [Ok((5, "e" + "f")), Err((True, "g" + "h")), Ok((6, "lit"))]

export "C" def echo_nested_list(xs: List[List[(Int, Str)]]) -> List[List[(Int, Str)]]:
    return xs

export "C" def make_nested_list() -> List[List[(Int, Str)]]:
    return [[(1, "p" + "q")], [(2, "r")]]
"###,
    )
    .expect("write affine tuple library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libafftupleown.a");
    let llvm_archive = temp.path().join("libafftuplellvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r###"use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Aff3 { a: i64, b: i64, c: i64 }
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Aff4 { a: i64, b: i64, c: i64, d: i64 }
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Aff5 { a: i64, b: i64, c: i64, d: i64, e: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut c_void, len: i64 }

unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut c_void;
    fn octo_free(p: *mut c_void);
    fn echo_pair(p: Aff3) -> Aff3;
    fn echo_nested(p: Aff4) -> Aff4;
    fn make_pair(n: i64, p: *const u8, len: i64) -> Aff3;
    fn make_lit() -> Aff3;
    fn make_nested(flag: bool, p: *const u8, len: i64) -> Aff4;
    fn echo_opt(p: Aff4) -> Aff4;
    fn make_opt(n: i64, p: *const u8, len: i64) -> Aff4;
    fn make_opt_lit() -> Aff4;
    fn echo_res(p: Aff4) -> Aff4;
    fn make_res(ok: bool, n: i64, p: *const u8, len: i64) -> Aff4;
    fn echo_res_mixed(p: Aff4) -> Aff4;
    fn make_res_ok(n: i64, p: *const u8, len: i64) -> Aff4;
    fn make_res_err(n: i64, p: *const u8, len: i64) -> Aff4;
    fn echo_res_wide(p: Aff5) -> Aff5;
    fn make_res_wide_ok(n: i64, p: *const u8, len: i64) -> Aff5;
    fn make_res_wide_err(flag: bool, n: i64, p: *const u8, len: i64) -> Aff5;
    fn echo_list(xs: CList) -> CList;
    fn make_list() -> CList;
    fn echo_opt_rows(xs: CList) -> CList;
    fn make_opt_rows() -> CList;
    fn echo_res_rows(xs: CList) -> CList;
    fn make_res_rows() -> CList;
    fn echo_nested_list(xs: CList) -> CList;
    fn make_nested_list() -> CList;
}

fn alloc_str(s: &str) -> (i64, i64) {
    let len = s.len() as i64;
    let p = unsafe { octo_alloc(len.max(1)) };
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p as *mut u8, s.len()); }
    (p as i64, len)
}
fn read_str(ptr: i64, len: i64) -> String {
    let bytes = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    String::from_utf8(bytes.to_vec()).unwrap()
}
fn free_str(ptr: i64) {
    if ptr != 0 { unsafe { octo_free(ptr as *mut c_void) }; }
}

fn main() {
    unsafe {
        // echo_pair
        let (p, l) = alloc_str("hello");
        let r = echo_pair(Aff3 { a: 7, b: p, c: l });
        assert_eq!((r.a, read_str(r.b, r.c).as_str()), (7, "hello"));
        free_str(r.b);

        // echo_nested
        let (p, l) = alloc_str("nested");
        let r = echo_nested(Aff4 { a: 1, b: p, c: l, d: 42 });
        assert_eq!((r.a, read_str(r.b, r.c).as_str(), r.d), (1, "nested", 42));
        free_str(r.b);

        // make_pair (borrowed arg)
        let s = "abc";
        let r = make_pair(3, s.as_ptr(), s.len() as i64);
        assert_eq!((r.a, read_str(r.b, r.c).as_str()), (3, "abc!"));
        free_str(r.b);

        // make_lit (literal cloned on return)
        let r = make_lit();
        assert_eq!((r.a, read_str(r.b, r.c).as_str()), (5, "lit"));
        free_str(r.b);

        // make_nested
        let s = "xy";
        let r = make_nested(true, s.as_ptr(), s.len() as i64);
        assert_eq!((r.a, read_str(r.b, r.c).as_str(), r.d), (1, "xyn", 9));
        free_str(r.b);

        // echo_opt Some/None
        let (p, l) = alloc_str("opt");
        let r = echo_opt(Aff4 { a: 0, b: 5, c: p, d: l });
        assert_eq!((r.a, r.b, read_str(r.c, r.d).as_str()), (0, 5, "opt"));
        free_str(r.c);
        let r = echo_opt(Aff4 { a: 1, b: 0, c: 0, d: 0 });
        assert_eq!((r.a, r.b, r.c, r.d), (1, 0, 0, 0));

        // make_opt
        let s = "o";
        let r = make_opt(4, s.as_ptr(), s.len() as i64);
        assert_eq!((r.a, r.b, read_str(r.c, r.d).as_str()), (0, 4, "oo"));
        free_str(r.c);
        let r = make_opt(-1, s.as_ptr(), s.len() as i64);
        assert_eq!((r.a, r.b, r.c, r.d), (1, 0, 0, 0));
        let r = make_opt_lit();
        assert_eq!((r.a, r.b, read_str(r.c, r.d).as_str()), (0, 7, "ol"));
        free_str(r.c);

        // echo_res Ok/Err
        let (p, l) = alloc_str("okstr");
        let r = echo_res(Aff4 { a: 0, b: 9, c: p, d: l });
        assert_eq!((r.a, r.b, read_str(r.c, r.d).as_str()), (0, 9, "okstr"));
        free_str(r.c);
        let (p, l) = alloc_str("errstr");
        let r = echo_res(Aff4 { a: 1, b: 1, c: p, d: l });
        assert_eq!((r.a, r.b, read_str(r.c, r.d).as_str()), (1, 1, "errstr"));
        free_str(r.c);

        // make_res
        let s = "r";
        let r = make_res(true, 2, s.as_ptr(), s.len() as i64);
        assert_eq!((r.a, r.b, read_str(r.c, r.d).as_str()), (0, 2, "rk"));
        free_str(r.c);
        let r = make_res(false, 2, s.as_ptr(), s.len() as i64);
        assert_eq!((r.a, r.b, read_str(r.c, r.d).as_str()), (1, 1, "re"));
        free_str(r.c);

        // mixed result ok/err
        let (p, l) = alloc_str("mix");
        let r = echo_res_mixed(Aff4 { a: 0, b: 11, c: p, d: l });
        assert_eq!((r.a, r.b, read_str(r.c, r.d).as_str()), (0, 11, "mix"));
        free_str(r.c);
        let r = echo_res_mixed(Aff4 { a: 1, b: 0, c: 23, d: 0 });
        assert_eq!((r.a, r.b, r.c, r.d), (1, 0, 23, 0));
        let s = "m";
        let r = make_res_ok(8, s.as_ptr(), s.len() as i64);
        assert_eq!((r.a, r.b, read_str(r.c, r.d).as_str()), (0, 8, "mm"));
        free_str(r.c);
        let r = make_res_err(77, s.as_ptr(), s.len() as i64);
        assert_eq!((r.a, r.b, r.c, r.d), (1, 0, 77, 0));

        // wide result (5 C words): Ok = [tag, int, ptr, len, 0], Err = [tag, ptr, len, bool, int]
        let (p, l) = alloc_str("wok");
        let r = echo_res_wide(Aff5 { a: 0, b: 13, c: p, d: l, e: 0 });
        assert_eq!((r.a, r.b, read_str(r.c, r.d).as_str(), r.e), (0, 13, "wok", 0));
        free_str(r.c);
        let (p, l) = alloc_str("werr");
        let r = echo_res_wide(Aff5 { a: 1, b: p, c: l, d: 1, e: 55 });
        assert_eq!((r.a, read_str(r.b, r.c).as_str(), r.d, r.e), (1, "werr", 1, 55));
        free_str(r.b);
        let s = "w";
        let r = make_res_wide_ok(14, s.as_ptr(), s.len() as i64);
        assert_eq!((r.a, r.b, read_str(r.c, r.d).as_str(), r.e), (0, 14, "ww", 0));
        free_str(r.c);
        let r = make_res_wide_err(true, 15, s.as_ptr(), s.len() as i64);
        assert_eq!((r.a, read_str(r.b, r.c).as_str(), r.d, r.e), (1, "wW", 1, 15));
        free_str(r.b);

        // list of (Int, Str)
        let elems = octo_alloc(48) as *mut Aff3;
        let (p0, l0) = alloc_str("one");
        let (p1, l1) = alloc_str("two");
        std::ptr::write(elems, Aff3 { a: 1, b: p0, c: l0 });
        std::ptr::write(elems.add(1), Aff3 { a: 2, b: p1, c: l1 });
        let r = echo_list(CList { ptr: elems as *mut c_void, len: 2 });
        assert_eq!(r.len, 2);
        let rp = r.ptr as *mut Aff3;
        let e0 = std::ptr::read(rp);
        let e1 = std::ptr::read(rp.add(1));
        assert_eq!((e0.a, read_str(e0.b, e0.c).as_str()), (1, "one"));
        assert_eq!((e1.a, read_str(e1.b, e1.c).as_str()), (2, "two"));
        free_str(e0.b); free_str(e1.b); octo_free(r.ptr);

        let r = make_list();
        assert_eq!(r.len, 2);
        let rp = r.ptr as *mut Aff3;
        let e0 = std::ptr::read(rp);
        let e1 = std::ptr::read(rp.add(1));
        assert_eq!((e0.a, read_str(e0.b, e0.c).as_str()), (1, "ab"));
        assert_eq!((e1.a, read_str(e1.b, e1.c).as_str()), (2, "lit"));
        free_str(e0.b); free_str(e1.b); octo_free(r.ptr);

        // Option tuple rows: C row 4 words [tag,w0,w1,w2]
        let rows = octo_alloc(96) as *mut Aff4;
        let (p0, l0) = alloc_str("ra");
        let (p1, l1) = alloc_str("rc");
        std::ptr::write(rows, Aff4 { a: 0, b: 10, c: p0, d: l0 });
        std::ptr::write(rows.add(1), Aff4 { a: 1, b: 0, c: 0, d: 0 });
        std::ptr::write(rows.add(2), Aff4 { a: 0, b: 12, c: p1, d: l1 });
        let r = echo_opt_rows(CList { ptr: rows as *mut c_void, len: 3 });
        assert_eq!(r.len, 3);
        let rp = r.ptr as *mut Aff4;
        let e0 = std::ptr::read(rp);
        let e1 = std::ptr::read(rp.add(1));
        let e2 = std::ptr::read(rp.add(2));
        assert_eq!((e0.a, e0.b, read_str(e0.c, e0.d).as_str()), (0, 10, "ra"));
        assert_eq!((e1.a, e1.b, e1.c, e1.d), (1, 0, 0, 0));
        assert_eq!((e2.a, e2.b, read_str(e2.c, e2.d).as_str()), (0, 12, "rc"));
        free_str(e0.c); free_str(e2.c); octo_free(r.ptr);

        let r = make_opt_rows();
        assert_eq!(r.len, 3);
        let rp = r.ptr as *mut Aff4;
        let e0 = std::ptr::read(rp);
        let e1 = std::ptr::read(rp.add(1));
        let e2 = std::ptr::read(rp.add(2));
        assert_eq!((e0.a, e0.b, read_str(e0.c, e0.d).as_str()), (0, 3, "cd"));
        assert_eq!((e1.a, e1.b, e1.c, e1.d), (1, 0, 0, 0));
        assert_eq!((e2.a, e2.b, read_str(e2.c, e2.d).as_str()), (0, 4, "lit"));
        free_str(e0.c); free_str(e2.c); octo_free(r.ptr);

        // Result tuple rows
        let rows = octo_alloc(128) as *mut Aff4;
        let (p0, l0) = alloc_str("x1");
        let (p2, l2) = alloc_str("x3");
        let (p4, l4) = alloc_str("x1");
        std::ptr::write(rows, Aff4 { a: 0, b: 5, c: p0, d: l0 });
        std::ptr::write(rows.add(1), Aff4 { a: 1, b: 1, c: p2, d: l2 });
        std::ptr::write(rows.add(2), Aff4 { a: 0, b: 6, c: p4, d: l4 });
        let (p3, l3) = alloc_str("x4");
        std::ptr::write(rows.add(3), Aff4 { a: 1, b: 0, c: p3, d: l3 });
        let r = echo_res_rows(CList { ptr: rows as *mut c_void, len: 4 });
        assert_eq!(r.len, 4);
        let rp = r.ptr as *mut Aff4;
        let e0 = std::ptr::read(rp);
        let e1 = std::ptr::read(rp.add(1));
        let e2 = std::ptr::read(rp.add(2));
        let e3 = std::ptr::read(rp.add(3));
        assert_eq!((e0.a, e0.b, read_str(e0.c, e0.d).as_str()), (0, 5, "x1"));
        assert_eq!((e1.a, e1.b, read_str(e1.c, e1.d).as_str()), (1, 1, "x3"));
        assert_eq!((e2.a, e2.b, read_str(e2.c, e2.d).as_str()), (0, 6, "x1"));
        assert_eq!((e3.a, e3.b, read_str(e3.c, e3.d).as_str()), (1, 0, "x4"));
        free_str(e0.c); free_str(e1.c); free_str(e2.c); free_str(e3.c); octo_free(r.ptr);

        let r = make_res_rows();
        assert_eq!(r.len, 3);
        let rp = r.ptr as *mut Aff4;
        let e0 = std::ptr::read(rp);
        let e1 = std::ptr::read(rp.add(1));
        let e2 = std::ptr::read(rp.add(2));
        assert_eq!((e0.a, e0.b, read_str(e0.c, e0.d).as_str()), (0, 5, "ef"));
        assert_eq!((e1.a, e1.b, read_str(e1.c, e1.d).as_str()), (1, 1, "gh"));
        assert_eq!((e2.a, e2.b, read_str(e2.c, e2.d).as_str()), (0, 6, "lit"));
        free_str(e0.c); free_str(e1.c); free_str(e2.c); octo_free(r.ptr);

        // Nested lists of pairs
        let inner0 = octo_alloc(24) as *mut Aff3;
        let (p0, l0) = alloc_str("pq");
        std::ptr::write(inner0, Aff3 { a: 1, b: p0, c: l0 });
        let outer = octo_alloc(16) as *mut CList;
        std::ptr::write(outer, CList { ptr: inner0 as *mut c_void, len: 1 });
        let r = echo_nested_list(CList { ptr: outer as *mut c_void, len: 1 });
        assert_eq!(r.len, 1);
        let orp = r.ptr as *mut CList;
        let o0 = std::ptr::read(orp);
        assert_eq!(o0.len, 1);
        let irp = o0.ptr as *mut Aff3;
        let i0 = std::ptr::read(irp);
        assert_eq!((i0.a, read_str(i0.b, i0.c).as_str()), (1, "pq"));
        free_str(i0.b); octo_free(o0.ptr); octo_free(r.ptr);

        let r = make_nested_list();
        assert_eq!(r.len, 2);
        let orp = r.ptr as *mut CList;
        for (idx, expect) in [(0usize, (1i64, "pq")), (1, (2, "r"))] {
            let o = std::ptr::read(orp.add(idx));
            assert_eq!(o.len, 1);
            let irp = o.ptr as *mut Aff3;
            let i0 = std::ptr::read(irp);
            assert_eq!((i0.a, read_str(i0.b, i0.c).as_str()), expect);
            free_str(i0.b); octo_free(o.ptr);
        }
        octo_free(r.ptr);
    }
    println!("affine tuple library ok");
}
"###,
    )
    .expect("write affine tuple host fixture");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let compile_host = |library: &str, name: &str| {
        let exe = temp.path().join(name);
        let compile = Command::new(&rustc)
            .args(["--edition=2024", "-C", "opt-level=2"])
            .arg(&host_source)
            .arg("-L")
            .arg(format!("native={}", temp.path().display()))
            .args(["-l", library, "-l", "static=octo_runtime_host", "-o"])
            .arg(&exe)
            .output()
            .expect("rustc starts");
        assert!(
            compile.status.success(),
            "host compile failed for {library}: {}",
            stderr(&compile)
        );
        exe
    };
    let owned_host = compile_host("static=afftupleown", "host-owned");
    let llvm_host = compile_host("static=afftuplellvm", "host-llvm");
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    assert_eq!(stdout(&owned_ran), "affine tuple library ok\n");
}

#[test]
fn owned_extern_c_affine_tuples_match_llvm() {
    let temp = TempDir::new("extern-affine-tuples");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r###"use std::ffi::c_void;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CAff3 { pub a: i64, pub b: i64, pub c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CAff4 { pub a: i64, pub b: i64, pub c: i64, pub d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut c_void, pub len: i64 }

unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut c_void;
    fn octo_free(ptr: *mut c_void);
}

unsafe fn take_bytes(ptr: i64, len: i64) -> Vec<u8> {
    let data = if ptr == 0 || len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    if ptr != 0 {
        unsafe { octo_free(ptr as *mut c_void) };
    }
    data
}
unsafe fn alloc_bytes(bytes: &[u8]) -> (i64, i64) {
    let p = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p as *mut u8, bytes.len()) };
    }
    (p as i64, bytes.len() as i64)
}
unsafe fn wrap(data: &[u8]) -> (i64, i64) {
    let mut out = Vec::with_capacity(data.len() + 2);
    out.push(b'<');
    out.extend_from_slice(data);
    out.push(b'>');
    unsafe { alloc_bytes(&out) }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_echo(x: CAff3) -> CAff3 {
    let data = unsafe { take_bytes(x.b, x.c) };
    let (p, l) = unsafe { wrap(&data) };
    CAff3 { a: x.a + 10, b: p, c: l }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_nested_echo(x: CAff4) -> CAff4 {
    let data = unsafe { take_bytes(x.b, x.c) };
    let (p, l) = unsafe { wrap(&data) };
    CAff4 { a: if x.a != 0 { 0 } else { 1 }, b: p, c: l, d: x.d + 100 }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_make(n: i64, p: *const u8, len: i64) -> CAff3 {
    let data = if p.is_null() || len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(p, len as usize) }.to_vec()
    };
    let (rp, rl) = unsafe { wrap(&data) };
    CAff3 { a: n * 2, b: rp, c: rl }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_opt_echo(x: CAff4) -> CAff4 {
    if x.a != 0 {
        return CAff4 { a: 1, b: 0, c: 0, d: 0 };
    }
    let data = unsafe { take_bytes(x.c, x.d) };
    let (p, l) = unsafe { wrap(&data) };
    CAff4 { a: 0, b: x.b + 1, c: p, d: l }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_opt_make(n: i64, p: *const u8, len: i64) -> CAff4 {
    if n < 0 {
        return CAff4 { a: 1, b: 0, c: 0, d: 0 };
    }
    let data = if p.is_null() || len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(p, len as usize) }.to_vec()
    };
    let (rp, rl) = unsafe { wrap(&data) };
    CAff4 { a: 0, b: n, c: rp, d: rl }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_res_echo(x: CAff4) -> CAff4 {
    if x.a == 0 {
        let data = unsafe { take_bytes(x.c, x.d) };
        let (p, l) = unsafe { wrap(&data) };
        CAff4 { a: 0, b: x.b + 2, c: p, d: l }
    } else {
        let data = unsafe { take_bytes(x.c, x.d) };
        let (p, l) = unsafe { wrap(&data) };
        CAff4 { a: 1, b: if x.b != 0 { 0 } else { 1 }, c: p, d: l }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_res_mixed_echo(x: CAff4) -> CAff4 {
    if x.a == 0 {
        let data = unsafe { take_bytes(x.c, x.d) };
        let (p, l) = unsafe { wrap(&data) };
        CAff4 { a: 0, b: x.b + 3, c: p, d: l }
    } else {
        CAff4 { a: 1, b: if x.b != 0 { 0 } else { 1 }, c: x.c + 4, d: 0 }
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_list_echo(xs: CList) -> CList {
    let raw: Vec<CAff3> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr as *const CAff3, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr) };
    }
    let out = unsafe { octo_alloc((raw.len() * 24) as i64) } as *mut CAff3;
    for (i, row) in raw.iter().enumerate() {
        let data = unsafe { take_bytes(row.b, row.c) };
        let (p, l) = unsafe { wrap(&data) };
        unsafe { out.add(i).write(CAff3 { a: row.a + 5, b: p, c: l }) };
    }
    CList { ptr: out as *mut c_void, len: raw.len() as i64 }
}

#[unsafe(no_mangle)]
pub extern "C" fn rs_tup_res_rows_echo(xs: CList) -> CList {
    let raw: Vec<CAff4> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr as *const CAff4, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr) };
    }
    let out = unsafe { octo_alloc((raw.len() * 32) as i64) } as *mut CAff4;
    for (i, row) in raw.iter().enumerate() {
        let out_row = if row.a == 0 {
            let data = unsafe { take_bytes(row.c, row.d) };
            let (p, l) = unsafe { wrap(&data) };
            CAff4 { a: 0, b: row.b + 7, c: p, d: l }
        } else {
            let data = unsafe { take_bytes(row.c, row.d) };
            let (p, l) = unsafe { wrap(&data) };
            CAff4 { a: 1, b: if row.b != 0 { 0 } else { 1 }, c: p, d: l }
        };
        unsafe { out.add(i).write(out_row) };
    }
    CList { ptr: out as *mut c_void, len: raw.len() as i64 }
}
"###,
    )
    .expect("write affine tuple bridge");
    let bridge = temp.path().join("libocto_affine_tuple_bridge.so");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let cdylib = Command::new(&rustc)
        .args([
            "--edition=2024",
            "-C",
            "panic=abort",
            "-C",
            "opt-level=2",
            "--crate-type=cdylib",
            "-o",
        ])
        .arg(&bridge)
        .arg(&bridge_source)
        .output()
        .expect("rustc starts");
    assert!(
        cdylib.status.success(),
        "failed to build bridge cdylib: {}",
        stderr(&cdylib)
    );
    let source = temp.path().join("extern_affine_tuples.octo");
    fs::write(
        &source,
        r###"extern "C":
    def rs_tup_echo(x: (Int, Str)) -> (Int, Str)
    def rs_tup_nested_echo(x: (Bool, (Str, Int))) -> (Bool, (Str, Int))
    def rs_tup_make(n: Int, s: Str) -> (Int, Str)
    def rs_tup_opt_echo(x: Option[(Int, Str)]) -> Option[(Int, Str)]
    def rs_tup_opt_make(n: Int, s: Str) -> Option[(Int, Str)]
    def rs_tup_res_echo(x: Result[(Int, Str), (Bool, Str)]) -> Result[(Int, Str), (Bool, Str)]
    def rs_tup_res_mixed_echo(x: Result[(Int, Str), (Bool, Int)]) -> Result[(Int, Str), (Bool, Int)]
    def rs_tup_list_echo(xs: List[(Int, Str)]) -> List[(Int, Str)]
    def rs_tup_res_rows_echo(xs: List[Result[(Int, Str), (Bool, Str)]]) -> List[Result[(Int, Str), (Bool, Str)]]

def show_pair(p: (Int, Str)):
    print(p.0)
    print(p.1)

def show_opt(o: Option[(Int, Str)]):
    match o:
        case Some(p):
            print("some")
            print(p.0)
            print(p.1)
        case None:
            print("none")

def show_res(v: Result[(Int, Str), (Bool, Str)]):
    match v:
        case Ok(p):
            print("ok")
            print(p.0)
            print(p.1)
        case Err(q):
            print("err")
            if q.0:
                print(1)
            else:
                print(0)
            print(q.1)

def main():
    a: (Int, Str) = (1, "x" + "y")
    b: (Int, Str) = rs_tup_echo(a)
    show_pair(b)
    c: (Int, Str) = rs_tup_make(3, "mk")
    show_pair(c)
    n: (Bool, (Str, Int)) = (True, ("n" + "s", 4))
    m: (Bool, (Str, Int)) = rs_tup_nested_echo(n)
    if m.0:
        print(1)
    else:
        print(0)
    print(m.1.0)
    print(m.1.1)
    o1: Option[(Int, Str)] = rs_tup_opt_echo(Some((5, "p" + "q")))
    show_opt(o1)
    none_a: Option[(Int, Str)] = None
    o2: Option[(Int, Str)] = rs_tup_opt_echo(none_a)
    show_opt(o2)
    o3: Option[(Int, Str)] = rs_tup_opt_make(6, "r")
    show_opt(o3)
    o4: Option[(Int, Str)] = rs_tup_opt_make(-1, "s")
    show_opt(o4)
    r1: Result[(Int, Str), (Bool, Str)] = rs_tup_res_echo(Ok((7, "t" + "u")))
    show_res(r1)
    r2: Result[(Int, Str), (Bool, Str)] = rs_tup_res_echo(Err((True, "v" + "w")))
    show_res(r2)
    r3: Result[(Int, Str), (Bool, Int)] = rs_tup_res_mixed_echo(Ok((8, "a" + "b")))
    match r3:
        case Ok(p):
            print("mok")
            print(p.0)
            print(p.1)
        case Err(q):
            print("merr")
            if q.0:
                print(1)
            else:
                print(0)
            print(q.1)
    r4: Result[(Int, Str), (Bool, Int)] = rs_tup_res_mixed_echo(Err((False, 9)))
    match r4:
        case Ok(p):
            print("mok")
            print(p.0)
            print(p.1)
        case Err(q):
            print("merr")
            if q.0:
                print(1)
            else:
                print(0)
            print(q.1)
    xs: List[(Int, Str)] = [(1, "c" + "d"), (2, "e")]
    ys: List[(Int, Str)] = rs_tup_list_echo(xs)
    print(len(ys))
    for i in 0..len(ys):
        p = ys[i].clone()
        print(p.0)
        print(p.1)
    rows: List[Result[(Int, Str), (Bool, Str)]] = [Ok((3, "f" + "g")), Err((True, "h" + "i"))]
    out: List[Result[(Int, Str), (Bool, Str)]] = rs_tup_res_rows_echo(rows)
    print(len(out))
    for j in 0..len(out):
        v = out[j].clone()
        show_res(v)
"###,
    )
    .expect("write extern affine tuple fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    assert_eq!(
        stdout(&llvm_run),
        r###"11
<xy>
6
<mk>
0
<ns>
104
some
6
<pq>
none
some
6
<r>
none
ok
9
<tu>
err
0
<vw>
mok
11
<ab>
merr
1
13
2
6
<cd>
7
<e>
2
ok
10
<fg>
err
0
<hi>
"###
    );
}

#[test]
fn owned_library_exports_affine_user_enum_options_and_results() {
    let temp = TempDir::new("library-affine-enum-enums");
    let source = temp.path().join("owned_affine_enum_enums.octo");
    fs::write(
        &source,
        r#"enum Msg:
    Blank
    Count(Int)
    Flag(Bool)
    Text(Str)

export "C" def opt_echo(x: Option[Msg]) -> Option[Msg]:
    return x

export "C" def opt_make(n: Int, s: Str) -> Option[Msg]:
    if n < 0:
        none: Option[Msg] = None
        return none
    if n == 0:
        return Some(Msg.Blank)
    if n == 1:
        return Some(Msg.Count(42))
    if n == 2:
        return Some(Msg.Flag(True))
    return Some(Msg.Text(s))

export "C" def opt_lit() -> Option[Msg]:
    return Some(Msg.Text("lit"))

export "C" def res_echo(x: Result[Msg, Int]) -> Result[Msg, Int]:
    return x

export "C" def res_make(ok: Bool, n: Int, s: Str) -> Result[Msg, Int]:
    if ok:
        return Ok(Msg.Text(s))
    return Err(n)

export "C" def res_lit() -> Result[Msg, Int]:
    return Ok(Msg.Text("ok" + "!"))

export "C" def res_rev_echo(x: Result[Int, Msg]) -> Result[Int, Msg]:
    return x

export "C" def res_rev_make(ok: Bool, n: Int) -> Result[Int, Msg]:
    if ok:
        return Ok(n)
    return Err(Msg.Text("e" + "r"))

export "C" def opt_rows_echo(xs: List[Option[Msg]]) -> List[Option[Msg]]:
    return xs

export "C" def opt_rows_make() -> List[Option[Msg]]:
    none: Option[Msg] = None
    return [Some(Msg.Text("a" + "b")), none, Some(Msg.Text("z"))]

export "C" def res_rows_echo(xs: List[Result[Msg, Int]]) -> List[Result[Msg, Int]]:
    return xs

export "C" def res_rows_make() -> List[Result[Msg, Int]]:
    return [Ok(Msg.Text("m" + "n")), Err(9), Ok(Msg.Blank)]
"#,
    )
    .expect("write affine enum library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libaffenumown.a");
    let llvm_archive = temp.path().join("libaffenumllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct COptMsg { tag: i64, inner: i64, payload: i64, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResMsgInt { tag: i64, w0: i64, w1: i64, w2: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CResIntMsg { tag: i64, w0: i64, w1: i64, w2: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CListOptMsg { ptr: *mut COptMsg, len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CListResMsgInt { ptr: *mut CResMsgInt, len: i64 }
unsafe extern "C" {
    fn opt_echo(x: COptMsg) -> COptMsg;
    fn opt_make(n: i64, s_ptr: i64, s_len: i64) -> COptMsg;
    fn opt_lit() -> COptMsg;
    fn res_echo(x: CResMsgInt) -> CResMsgInt;
    fn res_make(ok: bool, n: i64, s_ptr: i64, s_len: i64) -> CResMsgInt;
    fn res_lit() -> CResMsgInt;
    fn res_rev_echo(x: CResIntMsg) -> CResIntMsg;
    fn res_rev_make(ok: bool, n: i64) -> CResIntMsg;
    fn opt_rows_echo(xs: CListOptMsg) -> CListOptMsg;
    fn opt_rows_make() -> CListOptMsg;
    fn res_rows_echo(xs: CListResMsgInt) -> CListResMsgInt;
    fn res_rows_make() -> CListResMsgInt;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_str(s: &str) -> (i64, i64) {
    let p = unsafe { octo_alloc(s.len() as i64) };
    if !s.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
    }
    (p as i64, s.len() as i64)
}
fn take_str(ptr: i64, len: i64) -> String {
    let bytes = if ptr == 0 || len == 0 {
        vec![]
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    if ptr != 0 {
        unsafe { octo_free(ptr as *mut u8) };
    }
    String::from_utf8(bytes).unwrap()
}
fn show_msg(inner: i64, payload: i64, len: i64) -> String {
    match inner {
        0 => format!("blank:pad{}", payload == 0 && len == 0),
        1 => format!("count:{}:pad{}", payload, len == 0),
        2 => format!("flag:{}:pad{}", payload, len == 0),
        3 => format!("text:{}", take_str(payload, len)),
        _ => format!("bad:{inner}"),
    }
}
fn opt_some_text(s: &str) -> COptMsg {
    let (ptr, len) = alloc_str(s);
    COptMsg { tag: 0, inner: 3, payload: ptr, len }
}
fn opt_some_count(n: i64) -> COptMsg {
    COptMsg { tag: 0, inner: 1, payload: n, len: 0 }
}
fn opt_none() -> COptMsg {
    COptMsg { tag: 1, inner: 0, payload: 0, len: 0 }
}
fn show_opt(r: COptMsg) -> String {
    if r.tag == 0 {
        format!("some:{}", show_msg(r.inner, r.payload, r.len))
    } else {
        format!("none:pad{}", r.inner == 0 && r.payload == 0 && r.len == 0)
    }
}
fn res_ok_text(s: &str) -> CResMsgInt {
    let (ptr, len) = alloc_str(s);
    CResMsgInt { tag: 0, w0: 3, w1: ptr, w2: len }
}
fn res_ok_count(n: i64) -> CResMsgInt {
    CResMsgInt { tag: 0, w0: 1, w1: n, w2: 0 }
}
fn res_err_int(v: i64) -> CResMsgInt {
    CResMsgInt { tag: 1, w0: v, w1: 0, w2: 0 }
}
fn show_res(r: CResMsgInt) -> String {
    if r.tag == 0 {
        format!("ok:{}", show_msg(r.w0, r.w1, r.w2))
    } else {
        format!("err:{}:pad{}", r.w0, r.w1 == 0 && r.w2 == 0)
    }
}
fn res_rev_ok_int(v: i64) -> CResIntMsg {
    CResIntMsg { tag: 0, w0: v, w1: 0, w2: 0 }
}
fn res_rev_err_text(s: &str) -> CResIntMsg {
    let (ptr, len) = alloc_str(s);
    CResIntMsg { tag: 1, w0: 3, w1: ptr, w2: len }
}
fn show_res_rev(r: CResIntMsg) -> String {
    if r.tag == 0 {
        format!("ok:{}:pad{}", r.w0, r.w1 == 0 && r.w2 == 0)
    } else {
        format!("err:{}", show_msg(r.w0, r.w1, r.w2))
    }
}
fn alloc_opt_rows(rows: &[COptMsg]) -> CListOptMsg {
    let p = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut COptMsg;
    for (index, row) in rows.iter().enumerate() {
        unsafe { p.add(index).write(*row) };
    }
    CListOptMsg { ptr: p, len: rows.len() as i64 }
}
fn show_opt_rows(list: CListOptMsg) -> String {
    let rows = if list.len == 0 {
        vec![]
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rows.iter().map(|r| show_opt(*r)).collect::<Vec<_>>().join(",")
}
fn alloc_res_rows(rows: &[CResMsgInt]) -> CListResMsgInt {
    let p = unsafe { octo_alloc((rows.len() * 32) as i64) } as *mut CResMsgInt;
    for (index, row) in rows.iter().enumerate() {
        unsafe { p.add(index).write(*row) };
    }
    CListResMsgInt { ptr: p, len: rows.len() as i64 }
}
fn show_res_rows(list: CListResMsgInt) -> String {
    let rows = if list.len == 0 {
        vec![]
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr as *mut u8) };
    }
    rows.iter().map(|r| show_res(*r)).collect::<Vec<_>>().join(",")
}
fn main() {
    unsafe {
        println!("opt_echo={}", show_opt(opt_echo(opt_some_text("hi"))));
        println!("opt_echo_count={}", show_opt(opt_echo(opt_some_count(7))));
        println!("opt_echo_none={}", show_opt(opt_echo(opt_none())));
        let (p, l) = alloc_str("ab");
        let made = opt_make(5, p, l);
        octo_free(p as *mut u8);
        println!("opt_make_text={}", show_opt(made));
        let (p, l) = alloc_str("unused");
        let none = opt_make(-1, p, l);
        octo_free(p as *mut u8);
        println!("opt_make_none={}", show_opt(none));
        println!("opt_make_count={}", show_opt(opt_make(1, 0, 0)));
        println!("opt_make_flag={}", show_opt(opt_make(2, 0, 0)));
        println!("opt_make_blank={}", show_opt(opt_make(0, 0, 0)));
        println!("opt_lit={}", show_opt(opt_lit()));
        println!("res_echo_ok={}", show_res(res_echo(res_ok_text("xy"))));
        println!("res_echo_err={}", show_res(res_echo(res_err_int(-4))));
        let (p, l) = alloc_str("ab");
        let made = res_make(true, 8, p, l);
        octo_free(p as *mut u8);
        println!("res_make_ok={}", show_res(made));
        let (p, l) = alloc_str("unused");
        let made = res_make(false, 13, p, l);
        octo_free(p as *mut u8);
        println!("res_make_err={}", show_res(made));
        println!("res_lit={}", show_res(res_lit()));
        println!("res_rev_echo_ok={}", show_res_rev(res_rev_echo(res_rev_ok_int(5))));
        println!(
            "res_rev_echo_err={}",
            show_res_rev(res_rev_echo(res_rev_err_text("xy")))
        );
        println!("res_rev_make_ok={}", show_res_rev(res_rev_make(true, 6)));
        println!("res_rev_make_err={}", show_res_rev(res_rev_make(false, 0)));
        println!("opt_rows_echo={}", show_opt_rows(opt_rows_echo(alloc_opt_rows(&[opt_some_text("ab"), opt_none(), opt_some_count(3)]))));
        println!("opt_rows_make={}", show_opt_rows(opt_rows_make()));
        println!("res_rows_echo={}", show_res_rows(res_rows_echo(alloc_res_rows(&[res_ok_text("ab"), res_err_int(2)]))));
        println!("res_rows_make={}", show_res_rows(res_rows_make()));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write affine enum host");
    let host_exe = compile_host_exe(&host_source, &temp, "affenumllvm", "affenum-host");
    let llvm_out = Command::new(&host_exe).output().expect("host runs");
    assert!(
        llvm_out.status.success(),
        "LLVM host failed: {}",
        stderr(&llvm_out)
    );
    let owned_host_exe = compile_host_exe(&host_source, &temp, "affenumown", "affenum-owned-host");
    let owned_out = Command::new(&owned_host_exe)
        .output()
        .expect("owned host runs");
    assert!(
        owned_out.status.success(),
        "owned host failed: {}",
        stderr(&owned_out)
    );
    // Replace the LLVM archive symlink/name used by compile_host_exe.
    let _ = (&owned_archive, &llvm_archive);
    assert_eq!(stdout(&llvm_out), stdout(&owned_out));
}

#[test]
fn owned_extern_c_affine_user_enum_options_and_results_match_llvm() {
    let temp = TempDir::new("extern-affine-enum-enums");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"use std::ffi::c_void;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct COptMsg { pub tag: i64, pub inner: i64, pub payload: i64, pub len: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CResMsgInt { pub tag: i64, pub w0: i64, pub w1: i64, pub w2: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut c_void, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut c_void;
    fn octo_free(ptr: *mut c_void);
}
unsafe fn alloc_bytes(bytes: &[u8]) -> (i64, i64) {
    let p = unsafe { octo_alloc(bytes.len() as i64) };
    if !bytes.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p as *mut u8, bytes.len()) };
    }
    (p as i64, bytes.len() as i64)
}
unsafe fn take_bytes(ptr: i64, len: i64, free: bool) -> Vec<u8> {
    let data = if ptr == 0 || len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    if free && ptr != 0 {
        unsafe { octo_free(ptr as *mut c_void) };
    }
    data
}
unsafe fn wrap(data: &[u8]) -> (i64, i64) {
    let mut out = Vec::with_capacity(data.len() + 2);
    out.push(b'<');
    out.extend_from_slice(data);
    out.push(b'>');
    unsafe { alloc_bytes(&out) }
}
unsafe fn free_opt_msg(row: &COptMsg) {
    if row.tag == 0 && row.inner == 3 && row.payload != 0 {
        unsafe { octo_free(row.payload as *mut c_void) };
    }
}
unsafe fn free_res_msg_int(row: &CResMsgInt) {
    if row.tag == 0 && row.w0 == 3 && row.w1 != 0 {
        unsafe { octo_free(row.w1 as *mut c_void) };
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_echo(x: COptMsg) -> COptMsg {
    if x.tag != 0 {
        return COptMsg { tag: 0, inner: 0, payload: 0, len: 0 };
    }
    match x.inner {
        1 => COptMsg { tag: 0, inner: 1, payload: x.payload + 10, len: 0 },
        3 => {
            let data = unsafe { take_bytes(x.payload, x.len, true) };
            let (payload, len) = unsafe { wrap(&data) };
            COptMsg { tag: 0, inner: 3, payload, len }
        }
        0 => COptMsg { tag: 0, inner: 0, payload: 0, len: 0 },
        _ => {
            unsafe { free_opt_msg(&x) };
            COptMsg { tag: 0, inner: 2, payload: 1, len: 0 }
        }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_make(n: i64, p: i64, len: i64) -> COptMsg {
    if n == 0 {
        return COptMsg { tag: 1, inner: 0, payload: 0, len: 0 };
    }
    let data = unsafe { take_bytes(p, len, false) };
    let (payload, len) = unsafe { alloc_bytes(&data) };
    COptMsg { tag: 0, inner: 3, payload, len }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_echo(x: CResMsgInt) -> CResMsgInt {
    if x.tag == 0 {
        match x.w0 {
            1 => CResMsgInt { tag: 0, w0: 1, w1: x.w1 + 10, w2: 0 },
            3 => {
                let data = unsafe { take_bytes(x.w1, x.w2, true) };
                let (p, len) = unsafe { wrap(&data) };
                CResMsgInt { tag: 0, w0: 3, w1: p, w2: len }
            }
            _ => {
                unsafe { free_res_msg_int(&x) };
                CResMsgInt { tag: 0, w0: 0, w1: 0, w2: 0 }
            }
        }
    } else {
        CResMsgInt { tag: 1, w0: x.w0 + 5, w1: 0, w2: 0 }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_make(ok: bool, n: i64, p: i64, len: i64) -> CResMsgInt {
    if ok {
        let data = unsafe { take_bytes(p, len, false) };
        let (payload, len) = unsafe { alloc_bytes(&data) };
        CResMsgInt { tag: 0, w0: 3, w1: payload, w2: len }
    } else {
        CResMsgInt { tag: 1, w0: n, w1: 0, w2: 0 }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_opt_rows(xs: CList) -> CList {
    let raw: Vec<COptMsg> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr as *const COptMsg, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr) };
    }
    let out = unsafe { octo_alloc((raw.len() * 32) as i64) } as *mut COptMsg;
    for (i, row) in raw.iter().enumerate() {
        let out_row = if row.tag != 0 {
            COptMsg { tag: 0, inner: 0, payload: 0, len: 0 }
        } else {
            match row.inner {
                1 => COptMsg { tag: 0, inner: 1, payload: row.payload + 10, len: 0 },
                3 => {
                    let data = unsafe { take_bytes(row.payload, row.len, true) };
                    let (payload, len) = unsafe { wrap(&data) };
                    COptMsg { tag: 0, inner: 3, payload, len }
                }
                _ => COptMsg { tag: 0, inner: 0, payload: 0, len: 0 },
            }
        };
        unsafe { out.add(i).write(out_row) };
    }
    CList { ptr: out as *mut c_void, len: raw.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_res_rows(xs: CList) -> CList {
    let raw: Vec<CResMsgInt> = if xs.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(xs.ptr as *const CResMsgInt, xs.len as usize) }.to_vec()
    };
    if !xs.ptr.is_null() {
        unsafe { octo_free(xs.ptr) };
    }
    let out = unsafe { octo_alloc((raw.len() * 32) as i64) } as *mut CResMsgInt;
    for (i, row) in raw.iter().enumerate() {
        let out_row = if row.tag == 0 {
            match row.w0 {
                1 => CResMsgInt { tag: 0, w0: 1, w1: row.w1 + 10, w2: 0 },
                3 => {
                    let data = unsafe { take_bytes(row.w1, row.w2, true) };
                    let (p, len) = unsafe { wrap(&data) };
                    CResMsgInt { tag: 0, w0: 3, w1: p, w2: len }
                }
                _ => CResMsgInt { tag: 0, w0: 0, w1: 0, w2: 0 },
            }
        } else {
            CResMsgInt { tag: 1, w0: row.w0 + 1, w1: 0, w2: 0 }
        };
        unsafe { out.add(i).write(out_row) };
    }
    CList { ptr: out as *mut c_void, len: raw.len() as i64 }
}
"#,
    )
    .expect("write affine enum payload bridge");
    let bridge = temp.path().join("libocto_affine_enum_payload_bridge.so");
    compile_bridge_cdylib(&bridge_source, &bridge);
    let source = temp.path().join("extern_affine_enum_payloads.octo");
    fs::write(
        &source,
        r#"enum Msg:
    Blank
    Count(Int)
    Flag(Bool)
    Text(Str)

extern "C":
    def rs_opt_echo(x: Option[Msg]) -> Option[Msg]
    def rs_opt_make(n: Int, s: Str) -> Option[Msg]
    def rs_res_echo(x: Result[Msg, Int]) -> Result[Msg, Int]
    def rs_res_make(ok: Bool, n: Int, s: Str) -> Result[Msg, Int]
    def rs_opt_rows(xs: List[Option[Msg]]) -> List[Option[Msg]]
    def rs_res_rows(xs: List[Result[Msg, Int]]) -> List[Result[Msg, Int]]

def show_msg(m: Msg):
    match m:
        case Msg.Blank:
            print(-1)
        case Msg.Count(n):
            print(n)
        case Msg.Flag(b):
            if b:
                print(1)
            else:
                print(0)
        case Msg.Text(s):
            print(s)

def show_opt(x: Option[Msg]):
    match x:
        case Some(m):
            show_msg(m)
        case None:
            print(-2)

def show_res(x: Result[Msg, Int]):
    match x:
        case Ok(m):
            show_msg(m)
        case Err(n):
            print(n)

def show_opt_rows(xs: List[Option[Msg]]):
    for i in 0..len(xs):
        row: Option[Msg] = xs[i].clone()
        show_opt(row)

def show_res_rows(xs: List[Result[Msg, Int]]):
    for i in 0..len(xs):
        row: Result[Msg, Int] = xs[i].clone()
        show_res(row)

def main():
    show_opt(rs_opt_echo(Some(Msg.Text("hi"))))
    show_opt(rs_opt_echo(Some(Msg.Count(3))))
    show_opt(rs_opt_echo(Some(Msg.Text("lit"))))
    show_opt(rs_opt_echo(None))
    show_opt(rs_opt_make(1, "xy"))
    show_opt(rs_opt_make(0, "no"))
    show_res(rs_res_echo(Ok(Msg.Text("ab"))))
    show_res(rs_res_echo(Err(7)))
    show_res(rs_res_make(True, 0, "mn"))
    show_res(rs_res_make(False, 5, "zz"))
    none_row: Option[Msg] = None
    l1: List[Option[Msg]] = [Some(Msg.Text("a" + "b")), none_row, Some(Msg.Count(3))]
    show_opt_rows(rs_opt_rows(l1))
    l2: List[Result[Msg, Int]] = [Ok(Msg.Text("m" + "n")), Err(9), Ok(Msg.Count(2))]
    show_res_rows(rs_res_rows(l2))
"#,
    )
    .expect("write affine enum payload fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "<hi>\n13\n<lit>\n-1\nxy\n-2\n<ab>\n12\nmn\n5\n<ab>\n-1\n13\n<mn>\n10\n12\n";
    assert_eq!(stdout(&llvm_run), expected);
}

#[test]
fn owned_library_exports_mixed_plain_user_struct_results_and_lists() {
    let temp = TempDir::new("library-mixed-plain-struct-results");
    let source = temp.path().join("owned_mixed_plain_struct_results.octo");
    fs::write(
        &source,
        r#"struct Small:
    v: Int

struct Big:
    a: Int
    b: Bool
    c: Int

struct Aff:
    id: Int
    name: Str

struct AffBig:
    id: Int
    flag: Bool
    tag: Str

export "C" def echo_small(x: Result[Small, Int]) -> Result[Small, Int]:
    return x

export "C" def make_small_ok() -> Result[Small, Int]:
    return Ok(Small(5))

export "C" def make_small_err() -> Result[Small, Int]:
    return Err(-6)

export "C" def echo_big(x: Result[Big, Bool]) -> Result[Big, Bool]:
    return x

export "C" def echo_int_big(x: Result[Int, Big]) -> Result[Int, Big]:
    return x

export "C" def make_big_ok() -> Result[Big, Bool]:
    return Ok(Big(1, True, 3))

export "C" def make_big_err() -> Result[Big, Bool]:
    return Err(True)

export "C" def echo_aff(x: Result[Aff, Int]) -> Result[Aff, Int]:
    return x

export "C" def echo_aff_rev(x: Result[Int, Aff]) -> Result[Int, Aff]:
    return x

export "C" def make_aff_owned() -> Result[Aff, Int]:
    return Ok(Aff(2, "a" + "b"))

export "C" def make_aff_lit() -> Result[Aff, Int]:
    return Ok(Aff(3, "lit"))

export "C" def make_aff_err() -> Result[Aff, Int]:
    return Err(4)

export "C" def echo_aff_big(x: Result[AffBig, Bool]) -> Result[AffBig, Bool]:
    return x

export "C" def rows_echo_small(xs: List[Result[Small, Int]]) -> List[Result[Small, Int]]:
    return xs

export "C" def rows_make_small() -> List[Result[Small, Int]]:
    return [Ok(Small(1)), Err(2), Ok(Small(3))]

export "C" def rows_echo_big(xs: List[Result[Big, Bool]]) -> List[Result[Big, Bool]]:
    return xs

export "C" def rows_make_big() -> List[Result[Big, Bool]]:
    return [Ok(Big(1, True, 3)), Err(False)]

export "C" def rows_echo_aff(xs: List[Result[Aff, Int]]) -> List[Result[Aff, Int]]:
    return xs

export "C" def rows_make_aff() -> List[Result[Aff, Int]]:
    return [Ok(Aff(4, "c" + "d")), Err(5), Ok(Aff(6, "z"))]
"#,
    )
    .expect("write mixed plain/user-struct result library fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let owned_archive = temp.path().join("libmixedplainstructown.a");
    let llvm_archive = temp.path().join("libmixedplainstructllvm.a");
    for (backend, archive) in [(Some("owned"), &owned_archive), (None, &llvm_archive)] {
        let build = octo(backend)
            .args([
                "build",
                source_str,
                "--library",
                "-o",
                archive.to_str().unwrap(),
            ])
            .output()
            .expect("octo build starts");
        assert!(
            build.status.success(),
            "library build failed: {}",
            stderr(&build)
        );
    }
    let runtime = temp.path().join("libocto_runtime_host.a");
    let runtime_build = octo(None)
        .args(["runtime", "--host", "-o"])
        .arg(&runtime)
        .output()
        .expect("octo runtime starts");
    assert!(
        runtime_build.status.success(),
        "host runtime write failed: {}",
        stderr(&runtime_build)
    );
    let host_source = temp.path().join("host.rs");
    fs::write(
        &host_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
struct CRes3 { outer: i64, a: i64, b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CRes4 { outer: i64, a: i64, b: i64, c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CRes5 { outer: i64, a: i64, b: i64, c: i64, d: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
struct CList { ptr: *mut u8, len: i64 }
unsafe extern "C" {
    fn echo_small(x: CRes3) -> CRes3;
    fn make_small_ok() -> CRes3;
    fn make_small_err() -> CRes3;
    fn echo_big(x: CRes4) -> CRes4;
    fn echo_int_big(x: CRes4) -> CRes4;
    fn make_big_ok() -> CRes4;
    fn make_big_err() -> CRes4;
    fn echo_aff(x: CRes4) -> CRes4;
    fn echo_aff_rev(x: CRes4) -> CRes4;
    fn make_aff_owned() -> CRes4;
    fn make_aff_lit() -> CRes4;
    fn make_aff_err() -> CRes4;
    fn echo_aff_big(x: CRes5) -> CRes5;
    fn rows_echo_small(xs: CList) -> CList;
    fn rows_make_small() -> CList;
    fn rows_echo_big(xs: CList) -> CList;
    fn rows_make_big() -> CList;
    fn rows_echo_aff(xs: CList) -> CList;
    fn rows_make_aff() -> CList;
    fn octo_alloc(size: i64) -> *mut u8;
    fn octo_free(ptr: *mut u8);
    fn octo_runtime_finish();
}
fn alloc_str(s: &str) -> (i64, i64) {
    let p = unsafe { octo_alloc(s.len() as i64) };
    if !s.is_empty() {
        unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
    }
    (p as i64, s.len() as i64)
}
fn read_str(ptr: i64, len: i64) -> String {
    let bytes = if ptr == 0 || len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) }.to_vec()
    };
    if ptr != 0 {
        unsafe { octo_free(ptr as *mut u8) };
    }
    String::from_utf8(bytes).unwrap()
}
fn show3(v: CRes3) -> String { format!("{},{},{}", v.outer, v.a, v.b) }
fn show4(v: CRes4) -> String { format!("{},{},{},{}", v.outer, v.a, v.b, v.c) }
fn show5(v: CRes5) -> String {
    format!("{},{},{},{},{}", v.outer, v.a, v.b, v.c, v.d)
}
fn show_aff4(v: CRes4) -> String {
    if v.outer == 0 {
        format!("ok:{},{}", v.a, read_str(v.b, v.c))
    } else {
        format!("err:{},{}", v.a, v.b)
    }
}
fn show_aff_rev4(v: CRes4) -> String {
    if v.outer == 0 {
        format!("ok:{},{},{}", v.a, v.b, v.c)
    } else {
        format!("err:{},{}", v.a, read_str(v.b, v.c))
    }
}
fn show_affbig5(v: CRes5) -> String {
    if v.outer == 0 {
        format!("ok:{},{},{}", v.a, v.b, read_str(v.c, v.d))
    } else {
        format!("err:{},{},{},{}", v.a, v.b, v.c, v.d)
    }
}
fn take_rows<T: Copy>(list: CList) -> Vec<T> {
    let rows = if list.len == 0 {
        Vec::new()
    } else {
        unsafe { std::slice::from_raw_parts(list.ptr as *const T, list.len as usize) }.to_vec()
    };
    if !list.ptr.is_null() {
        unsafe { octo_free(list.ptr) };
    }
    rows
}
fn rows_text<T: Copy>(rows: &[T], render: fn(T) -> String) -> String {
    format!(
        "{}:{}",
        rows.len(),
        rows.iter().map(|r| render(*r)).collect::<Vec<_>>().join(";")
    )
}
fn main() {
    unsafe {
        println!("echo_small_ok={}", show3(echo_small(CRes3 { outer: 0, a: 5, b: 0 })));
        println!("echo_small_pad={}", show3(echo_small(CRes3 { outer: 0, a: 9, b: 99 })));
        println!("echo_small_err={}", show3(echo_small(CRes3 { outer: 7, a: 5, b: 99 })));
        println!("make_small_ok={}", show3(make_small_ok()));
        println!("make_small_err={}", show3(make_small_err()));
        println!("echo_big_ok={}", show4(echo_big(CRes4 { outer: 0, a: 2, b: 7, c: 5 })));
        println!("echo_big_err={}", show4(echo_big(CRes4 { outer: 5, a: 2, b: 0, c: 5 })));
        println!("echo_big_false={}", show4(echo_big(CRes4 { outer: 0, a: 2, b: 0, c: 5 })));
        println!("echo_big_err_false={}", show4(echo_big(CRes4 { outer: 9, a: 0, b: 0, c: 0 })));
        println!("make_big_ok={}", show4(make_big_ok()));
        println!("make_big_err={}", show4(make_big_err()));
        println!("echo_int_big_ok={}", show4(echo_int_big(CRes4 { outer: 0, a: -9, b: 99, c: 99 })));
        println!("echo_int_big_err={}", show4(echo_int_big(CRes4 { outer: 5, a: 3, b: 7, c: 6 })));
        println!("echo_int_big_err_false={}", show4(echo_int_big(CRes4 { outer: 1, a: 3, b: 0, c: 6 })));
        let (ptr, len) = alloc_str("hi");
        println!("echo_aff_ok={}", show_aff4(echo_aff(CRes4 { outer: 0, a: 7, b: ptr, c: len })));
        println!("echo_aff_err={}", show_aff4(echo_aff(CRes4 { outer: 5, a: 12, b: 0, c: 0 })));
        let (ptr, len) = alloc_str("k");
        println!("echo_aff_short={}", show_aff4(echo_aff(CRes4 { outer: 0, a: 8, b: ptr, c: len })));
        println!("echo_aff_rev_ok={}", show_aff_rev4(echo_aff_rev(CRes4 { outer: 0, a: 15, b: 99, c: 99 })));
        let (ptr, len) = alloc_str("zz");
        println!("echo_aff_rev_err={}", show_aff_rev4(echo_aff_rev(CRes4 { outer: 5, a: 7, b: ptr, c: len })));
        println!("make_aff_owned={}", show_aff4(make_aff_owned()));
        println!("make_aff_lit={}", show_aff4(make_aff_lit()));
        println!("make_aff_err={}", show_aff4(make_aff_err()));
        let (ptr, len) = alloc_str("q");
        println!("echo_affbig_ok={}", show_affbig5(echo_aff_big(CRes5 { outer: 0, a: 4, b: 7, c: ptr, d: len })));
        let (ptr2, len2) = alloc_str("w");
        println!("echo_affbig_false={}", show_affbig5(echo_aff_big(CRes5 { outer: 0, a: 4, b: 0, c: ptr2, d: len2 })));
        println!("echo_affbig_err={}", show_affbig5(echo_aff_big(CRes5 { outer: 5, a: 9, b: 99, c: 99, d: 99 })));
        let ptr = octo_alloc(3 * std::mem::size_of::<CRes3>() as i64);
        (ptr as *mut CRes3).write(CRes3 { outer: 0, a: 1, b: 99 });
        (ptr.add(std::mem::size_of::<CRes3>()) as *mut CRes3).write(CRes3 { outer: 7, a: 2, b: 99 });
        (ptr.add(2 * std::mem::size_of::<CRes3>()) as *mut CRes3).write(CRes3 { outer: 0, a: 3, b: 0 });
        let out = take_rows::<CRes3>(rows_echo_small(CList { ptr, len: 3 }));
        println!("rows_echo_small={}", rows_text(&out, show3));
        let out = take_rows::<CRes3>(rows_make_small());
        println!("rows_make_small={}", rows_text(&out, show3));
        let ptr = octo_alloc(2 * std::mem::size_of::<CRes4>() as i64);
        (ptr as *mut CRes4).write(CRes4 { outer: 0, a: 1, b: 9, c: 2 });
        (ptr.add(std::mem::size_of::<CRes4>()) as *mut CRes4).write(CRes4 { outer: 5, a: 3, b: 99, c: 99 });
        let out = take_rows::<CRes4>(rows_echo_big(CList { ptr, len: 2 }));
        println!("rows_echo_big={}", rows_text(&out, show4));
        let out = take_rows::<CRes4>(rows_make_big());
        println!("rows_make_big={}", rows_text(&out, show4));
        let ptr = octo_alloc(2 * std::mem::size_of::<CRes4>() as i64);
        let (sp, sl) = alloc_str("a");
        (ptr as *mut CRes4).write(CRes4 { outer: 0, a: 3, b: sp, c: sl });
        (ptr.add(std::mem::size_of::<CRes4>()) as *mut CRes4).write(CRes4 { outer: 1, a: 9, b: 0, c: 0 });
        let out = take_rows::<CRes4>(rows_echo_aff(CList { ptr, len: 2 }));
        println!("rows_echo_aff={}", rows_text(&out, show_aff4));
        let out = take_rows::<CRes4>(rows_make_aff());
        println!("rows_make_aff={}", rows_text(&out, show_aff4));
        octo_runtime_finish();
    }
}
"#,
    )
    .expect("write mixed plain/user-struct result host fixture");
    let owned_host = compile_host_exe(
        &host_source,
        &temp,
        "static=mixedplainstructown",
        "host-owned",
    );
    let llvm_host = compile_host_exe(
        &host_source,
        &temp,
        "static=mixedplainstructllvm",
        "host-llvm",
    );
    let owned_ran = Command::new(&owned_host).output().expect("owned host runs");
    let llvm_ran = Command::new(&llvm_host).output().expect("llvm host runs");
    assert_eq!(
        owned_ran.status.code(),
        Some(0),
        "owned stderr: {}",
        stderr(&owned_ran)
    );
    assert_eq!(stderr(&owned_ran), "");
    assert_eq!(
        llvm_ran.status.code(),
        Some(0),
        "llvm stderr: {}",
        stderr(&llvm_ran)
    );
    assert_eq!(stderr(&llvm_ran), "");
    assert_eq!(
        stdout(&owned_ran),
        stdout(&llvm_ran),
        "owned and LLVM library host outputs differ"
    );
    let expected = "echo_small_ok=0,5,0\necho_small_pad=0,9,0\necho_small_err=1,5,0\nmake_small_ok=0,5,0\nmake_small_err=1,-6,0\necho_big_ok=0,2,1,5\necho_big_err=1,1,0,0\necho_big_false=0,2,0,5\necho_big_err_false=1,0,0,0\nmake_big_ok=0,1,1,3\nmake_big_err=1,1,0,0\necho_int_big_ok=0,-9,0,0\necho_int_big_err=1,3,1,6\necho_int_big_err_false=1,3,0,6\necho_aff_ok=ok:7,hi\necho_aff_err=err:12,0\necho_aff_short=ok:8,k\necho_aff_rev_ok=ok:15,0,0\necho_aff_rev_err=err:7,zz\nmake_aff_owned=ok:2,ab\nmake_aff_lit=ok:3,lit\nmake_aff_err=err:4,0\necho_affbig_ok=ok:4,1,q\necho_affbig_false=ok:4,0,w\necho_affbig_err=err:1,0,0,0\nrows_echo_small=3:0,1,0;1,2,0;0,3,0\nrows_make_small=3:0,1,0;1,2,0;0,3,0\nrows_echo_big=2:0,1,1,2;1,1,0,0\nrows_make_big=2:0,1,1,3;1,0,0,0\nrows_echo_aff=2:ok:3,a;err:9,0\nrows_make_aff=3:ok:4,cd;err:5,0;ok:6,z\n";
    assert_eq!(stdout(&owned_ran), expected);
    assert_eq!(stdout(&llvm_ran), expected);
}
#[test]
fn owned_extern_c_mixed_plain_user_struct_results_match_llvm() {
    let temp = TempDir::new("extern-mixed-plain-struct-results");
    let bridge_source = temp.path().join("bridge.rs");
    fs::write(
        &bridge_source,
        r#"#[repr(C)]
#[derive(Clone, Copy)]
pub struct CRes3 { pub outer: i64, pub a: i64, pub b: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CRes4 { pub outer: i64, pub a: i64, pub b: i64, pub c: i64 }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CList { pub ptr: *mut u8, pub len: i64 }
unsafe extern "C" {
    fn octo_alloc(size: i64) -> *mut u8;
}
fn alloc_str(s: &str) -> (i64, i64) {
    let p = unsafe { octo_alloc(s.len() as i64) };
    unsafe { std::ptr::copy_nonoverlapping(s.as_ptr(), p, s.len()) };
    (p as i64, s.len() as i64)
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_small_make_ok() -> CRes3 { CRes3 { outer: 0, a: 5, b: 0 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_small_make_err() -> CRes3 { CRes3 { outer: 7, a: -6, b: 99 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_small_echo(x: CRes3) -> CRes3 { x }
#[unsafe(no_mangle)]
pub extern "C" fn rs_big_make() -> CRes4 { CRes4 { outer: 0, a: 1, b: 1, c: 3 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_big_echo(x: CRes4) -> CRes4 { x }
#[unsafe(no_mangle)]
pub extern "C" fn rs_int_big_make() -> CRes4 { CRes4 { outer: 5, a: 3, b: 1, c: 6 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_int_big_echo(x: CRes4) -> CRes4 { x }
#[unsafe(no_mangle)]
pub extern "C" fn rs_aff_make() -> CRes4 {
    let (p, l) = alloc_str("hi");
    CRes4 { outer: 0, a: 7, b: p, c: l }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_aff_err_make() -> CRes4 { CRes4 { outer: 5, a: 12, b: 0, c: 0 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_aff_echo(x: CRes4) -> CRes4 { x }
#[unsafe(no_mangle)]
pub extern "C" fn rs_aff_rev_make() -> CRes4 {
    let (p, l) = alloc_str("zz");
    CRes4 { outer: 5, a: 7, b: p, c: l }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_aff_rev_ok_make() -> CRes4 { CRes4 { outer: 0, a: 15, b: 0, c: 0 } }
#[unsafe(no_mangle)]
pub extern "C" fn rs_aff_rev_echo(x: CRes4) -> CRes4 { x }
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_small_make() -> CList {
    let rows = [
        CRes3 { outer: 0, a: 1, b: 0 },
        CRes3 { outer: 7, a: 2, b: 99 },
        CRes3 { outer: 0, a: 3, b: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CRes3>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<CRes3>()) as *mut CRes3).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_small_echo(xs: CList) -> CList { xs }
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_big_make() -> CList {
    let rows = [
        CRes4 { outer: 0, a: 1, b: 1, c: 3 },
        CRes4 { outer: 5, a: 0, b: 0, c: 0 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CRes4>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<CRes4>()) as *mut CRes4).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_aff_make() -> CList {
    let (p1, l1) = alloc_str("ab");
    let (p2, l2) = alloc_str("cd");
    let rows = [
        CRes4 { outer: 0, a: 4, b: p1, c: l1 },
        CRes4 { outer: 1, a: 5, b: 0, c: 0 },
        CRes4 { outer: 0, a: 6, b: p2, c: l2 },
    ];
    let ptr = unsafe { octo_alloc((rows.len() * std::mem::size_of::<CRes4>()) as i64) };
    for (index, row) in rows.iter().enumerate() {
        unsafe { (ptr.add(index * std::mem::size_of::<CRes4>()) as *mut CRes4).write(*row) };
    }
    CList { ptr, len: rows.len() as i64 }
}
#[unsafe(no_mangle)]
pub extern "C" fn rs_rows_aff_echo(xs: CList) -> CList { xs }
"#,
    )
    .expect("write mixed plain/user-struct result bridge");
    let bridge = temp.path().join("libocto_mixed_plain_struct_bridge.so");
    compile_bridge_cdylib(&bridge_source, &bridge);
    let source = temp.path().join("extern_mixed_plain_struct_results.octo");
    fs::write(
        &source,
        r#"struct Small:
    v: Int

struct Big:
    a: Int
    b: Bool
    c: Int

struct Aff:
    id: Int
    name: Str

extern "C":
    def rs_small_make_ok() -> Result[Small, Int]
    def rs_small_make_err() -> Result[Small, Int]
    def rs_small_echo(x: Result[Small, Int]) -> Result[Small, Int]
    def rs_big_make() -> Result[Big, Bool]
    def rs_big_echo(x: Result[Big, Bool]) -> Result[Big, Bool]
    def rs_int_big_make() -> Result[Int, Big]
    def rs_int_big_echo(x: Result[Int, Big]) -> Result[Int, Big]
    def rs_aff_make() -> Result[Aff, Int]
    def rs_aff_err_make() -> Result[Aff, Int]
    def rs_aff_echo(x: Result[Aff, Int]) -> Result[Aff, Int]
    def rs_aff_rev_make() -> Result[Int, Aff]
    def rs_aff_rev_ok_make() -> Result[Int, Aff]
    def rs_aff_rev_echo(x: Result[Int, Aff]) -> Result[Int, Aff]
    def rs_rows_small_make() -> List[Result[Small, Int]]
    def rs_rows_small_echo(xs: List[Result[Small, Int]]) -> List[Result[Small, Int]]
    def rs_rows_big_make() -> List[Result[Big, Bool]]
    def rs_rows_aff_make() -> List[Result[Aff, Int]]
    def rs_rows_aff_echo(xs: List[Result[Aff, Int]]) -> List[Result[Aff, Int]]

def bit(value: Bool) -> Int:
    if value:
        return 1
    return 0

def show_small(r: Result[Small, Int]):
    match r:
        case Ok(s):
            print(0)
            print(s.v)
        case Err(e):
            print(1)
            print(e)

def show_big(r: Result[Big, Bool]):
    match r:
        case Ok(b):
            print(0)
            print(b.a)
            print(bit(b.b))
            print(b.c)
        case Err(e):
            print(1)
            print(bit(e))

def show_int_big(r: Result[Int, Big]):
    match r:
        case Ok(v):
            print(0)
            print(v)
        case Err(b):
            print(1)
            print(b.a)
            print(bit(b.b))
            print(b.c)

def show_aff(r: Result[Aff, Int]):
    match r:
        case Ok(a):
            print(0)
            print(a.id)
            print(a.name)
        case Err(e):
            print(1)
            print(e)

def show_aff_rev(r: Result[Int, Aff]):
    match r:
        case Ok(v):
            print(0)
            print(v)
        case Err(a):
            print(1)
            print(a.id)
            print(a.name)

def show_small_rows(xs: List[Result[Small, Int]]):
    for i in 0..len(xs):
        row: Result[Small, Int] = xs[i].clone()
        show_small(row)

def show_big_rows(xs: List[Result[Big, Bool]]):
    for i in 0..len(xs):
        row: Result[Big, Bool] = xs[i].clone()
        show_big(row)

def show_aff_rows(xs: List[Result[Aff, Int]]):
    for i in 0..len(xs):
        row: Result[Aff, Int] = xs[i].clone()
        show_aff(row)

def main():
    show_small(rs_small_make_ok())
    show_small(rs_small_make_err())
    show_small(rs_small_echo(Ok(Small(9))))
    show_small(rs_small_echo(Err(-4)))
    show_big(rs_big_make())
    show_big(rs_big_echo(Ok(Big(2, False, 5))))
    show_big(rs_big_echo(Err(True)))
    show_int_big(rs_int_big_make())
    show_int_big(rs_int_big_echo(Ok(-9)))
    show_int_big(rs_int_big_echo(Err(Big(3, True, 6))))
    show_aff(rs_aff_make())
    show_aff(rs_aff_err_make())
    show_aff(rs_aff_echo(Ok(Aff(8, "k" + "k"))))
    show_aff_rev(rs_aff_rev_make())
    show_aff_rev(rs_aff_rev_ok_make())
    show_aff_rev(rs_aff_rev_echo(Err(Aff(9, "z" + "z"))))
    show_small_rows(rs_rows_small_make())
    small_in: List[Result[Small, Int]] = [Ok(Small(4)), Err(5)]
    show_small_rows(rs_rows_small_echo(small_in))
    show_big_rows(rs_rows_big_make())
    show_aff_rows(rs_rows_aff_make())
    aff_in: List[Result[Aff, Int]] = [Ok(Aff(2, "x" + "y")), Err(3)]
    show_aff_rows(rs_rows_aff_echo(aff_in))
"#,
    )
    .expect("write extern mixed plain/user-struct result fixture");
    let source_str = source.to_str().expect("utf-8 path");
    let bridge_str = bridge.to_str().expect("utf-8 path");
    let llvm_run = octo(None)
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("llvm run starts");
    let owned_run = octo(Some("owned"))
        .args(["run", source_str, "--link", bridge_str])
        .output()
        .expect("owned run starts");
    assert_eq!(
        owned_run.status.code(),
        llvm_run.status.code(),
        "exit mismatch; owned stderr: {}",
        stderr(&owned_run)
    );
    assert_eq!(stdout(&owned_run), stdout(&llvm_run), "stdout mismatch");
    assert_eq!(stderr(&owned_run), stderr(&llvm_run), "stderr mismatch");
    let expected = "0\n5\n1\n-6\n0\n9\n1\n-4\n0\n1\n1\n3\n0\n2\n0\n5\n1\n1\n1\n3\n1\n6\n0\n-9\n1\n3\n1\n6\n0\n7\nhi\n1\n12\n0\n8\nkk\n1\n7\nzz\n0\n15\n1\n9\nzz\n0\n1\n1\n2\n0\n3\n0\n4\n1\n5\n0\n1\n1\n3\n1\n0\n0\n4\nab\n1\n5\n0\n6\ncd\n0\n2\nxy\n1\n3\n";
    assert_eq!(stdout(&llvm_run), expected);
}
