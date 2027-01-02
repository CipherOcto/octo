//! Integration tests for the `octo-dev` repository tool (D105).

use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repo root exists")
}

fn dev() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_octo-dev"));
    command.current_dir(repo_root());
    command
}

fn assert_success_no_stderr(output: &Output, what: &str) {
    assert!(
        output.status.success(),
        "{what} failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.stderr.is_empty(),
        "{what} wrote stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_silent_success(output: &Output, what: &str) {
    assert!(
        output.status.success(),
        "{what} failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.stdout.is_empty(), "{what} wrote stdout");
    assert!(
        output.stderr.is_empty(),
        "{what} wrote stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn audit_and_counts_check_are_clean() {
    assert_silent_success(&dev().arg("audit").output().expect("audit starts"), "audit");
    assert_silent_success(
        &dev()
            .args(["counts", "--check"])
            .output()
            .expect("counts starts"),
        "counts --check",
    );
}

#[test]
fn root_agent_guide_lists_worker_guides_within_context_budget() {
    let root = repo_root();
    let agents = fs::read_to_string(root.join("AGENTS.md")).expect("AGENTS.md exists");
    assert!(
        agents.len() <= 32 * 1024,
        "AGENTS.md is {} bytes, over the 32 KiB context budget",
        agents.len()
    );
    assert!(agents.contains("## Worker guides"));
    for guide in [
        "crates/compiler/guides/frontend.md",
        "crates/compiler/guides/ownership-dataflow.md",
        "crates/compiler/guides/proof.md",
        "crates/compiler/guides/backends.md",
        "crates/devtool/guides/tooling.md",
    ] {
        assert!(agents.contains(guide), "AGENTS.md does not link {guide}");
        let text = fs::read_to_string(root.join(guide)).expect("worker guide exists");
        assert!(
            text.contains("AGENTS.md"),
            "{guide} does not link the root AGENTS.md"
        );
        assert!(
            text.contains("docs/design.md"),
            "{guide} does not link docs/design.md"
        );
        assert!(
            !text.contains("compiler unit tests"),
            "{guide} duplicates the generated suite-total label"
        );
    }
}

#[test]
fn counts_prints_derived_facts() {
    let output = dev().arg("counts").output().expect("counts starts");
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in [
        "compiler unit tests: 725",
        "UI cases: 205",
        "run cases: 81",
        "oracle cases: 80",
        "trace cases: 48",
        "prove cases: 240",
        "wasm C exports: 709",
    ] {
        assert!(
            stdout.lines().any(|got| got == line),
            "missing `{line}` in:\n{stdout}"
        );
    }
}

#[test]
fn snapshots_are_fresh() {
    assert_silent_success(
        &dev()
            .args(["refresh", "--check"])
            .output()
            .expect("refresh starts"),
        "refresh --check",
    );
}

#[test]
fn outline_prints_declarations_and_signatures() {
    let output = dev()
        .args(["outline", "tests/ui/ir_const/input.octo"])
        .output()
        .expect("outline starts");
    assert_success_no_stderr(&output, "outline");
    let expected = "\
file: tests/ui/ir_const/input.octo
module: <implicit>
constants:
  const BASE: Int = 6
  const NEG: Int = -BASE + 8
  const FLAG: Bool = NEG < 0 or False
  const LABEL: Str = \"hi\"
functions:
  def main()
";
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    let output = dev()
        .args(["outline", "tests/ui/ir_generic_adts/input.octo"])
        .output()
        .expect("outline starts");
    assert_success_no_stderr(&output, "outline");
    let expected = "\
file: tests/ui/ir_generic_adts/input.octo
module: <implicit>
structs:
  struct Box[T]:
    value: T
  struct Pair[A, B]:
    first: A
    second: B
enums:
  enum Maybe[T]:
    Some(T)
    Empty
functions:
  def Box.get[T](self: ref Box[T]) -> T
  def make_pair[T](x: T, y: T) -> Pair[T, T]
  def keep[T](m: Maybe[T], fallback: T) -> T
  def main()
";
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    let output = dev()
        .args(["outline", "tests/run/module_alias_access/input.octo"])
        .output()
        .expect("outline starts");
    assert_success_no_stderr(&output, "outline");
    let expected = "\
file: tests/run/module_alias_access/input.octo
module: app
imports:
  \"lib/util.octo\" as util
functions:
  def main()
";
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    let output = dev()
        .args(["outline", "tests/run/module_reexport/lib/mid.octo"])
        .output()
        .expect("outline starts");
    assert_success_no_stderr(&output, "outline");
    let expected = "\
file: tests/run/module_reexport/lib/mid.octo
module: mid
imports:
  pub \"base.octo\"
functions:
  pub def doubled(x: Int) -> Int
";
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    let output = dev()
        .args(["outline", "tests/run/generic_modules/lib/util.octo"])
        .output()
        .expect("outline starts");
    assert_success_no_stderr(&output, "outline");
    let expected = "\
file: tests/run/generic_modules/lib/util.octo
module: util
imports:
  prelude
structs:
  pub struct Point:
    pub x: Int
    pub y: Int
functions:
  pub def pick[T](a: T, b: T) -> T
  pub def first[T](xs: List[T]) -> T
  pub def bump[T](x: T) -> T
";
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);
}

#[test]
fn outline_and_show_render_attributes() {
    let output = dev()
        .args(["outline", "tests/ui/attribute_rejected/input.octo"])
        .output()
        .expect("outline starts");
    assert_success_no_stderr(&output, "outline");
    let expected = "\
file: tests/ui/attribute_rejected/input.octo
module: <implicit>
constants:
  @pure
  const LIMIT: Int = 3
structs:
  @derive(Eq, Show)
  @doc(\"point\")
  pub struct Point:
    @range(0, 10)
    pub x: Int
    y: Int
enums:
  @flags
  enum Color:
    @deprecated(\"old\")
    Red
    Blue
traits:
  @marker
  trait Named:
    @sig
    def name(self: ref Self) -> Int
impls:
  @impl_marker
  impl Named for Point:
    @fast
    def Point.name(self: ref Point) -> Int
functions:
  @entry
  def main()
tests:
  @smoke
  \"main\"
";
    assert_eq!(String::from_utf8_lossy(&output.stdout), expected);

    let show = dev()
        .args(["show", "tests/ui/attribute_rejected/input.octo", "Point"])
        .output()
        .expect("show starts");
    assert_success_no_stderr(&show, "show");
    assert_eq!(
        String::from_utf8_lossy(&show.stdout),
        "kind=struct name=Point visibility=pub type_params= span=0:3:5\nattribute=@derive(Eq, Show)\nattribute=@doc(\"point\")\nattribute=@range(0, 10)\nfield x: Int visible=pub\nfield y: Int visible=private\n"
    );

    let show = dev()
        .args(["show", "tests/ui/attribute_rejected/input.octo", "Color"])
        .output()
        .expect("show starts");
    assert_success_no_stderr(&show, "show");
    assert_eq!(
        String::from_utf8_lossy(&show.stdout),
        "kind=enum name=Color visibility=private type_params= span=0:9:1\nattribute=@flags\nattribute=@deprecated(\"old\")\nvariant Red\nvariant Blue\n"
    );

    let show = dev()
        .args(["show", "tests/ui/attribute_rejected/input.octo", "Named"])
        .output()
        .expect("show starts");
    assert_success_no_stderr(&show, "show");
    assert_eq!(
        String::from_utf8_lossy(&show.stdout),
        "kind=trait name=Named visibility=private span=0:15:1\nattribute=@marker\nattribute=@sig\nmethod name(self: ref Self) -> Int\n"
    );
}

#[test]
fn outline_usage_and_errors() {
    let output = dev().arg("outline").output().expect("outline starts");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("exactly one source file"));

    let output = dev()
        .args(["outline", "tests/ui/does_not_exist/input.octo"])
        .output()
        .expect("outline starts");
    assert_eq!(output.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot read"));
}

#[test]
fn map_show_and_deps_are_deterministic_single_file_queries() {
    let map = dev()
        .args(["map", "tests/ui/ir_generic_adts/input.octo"])
        .output()
        .expect("map starts");
    assert_success_no_stderr(&map, "map");
    let expected = "\
module input
file tests/ui/ir_generic_adts/input.octo
imports:
declarations:
  1:1 struct Box
  4:1 struct Pair
  8:1 enum Maybe
  12:1 def Box.get
  15:1 def make_pair
  18:1 def keep
  25:1 def main
";
    assert_eq!(String::from_utf8_lossy(&map.stdout), expected);

    let map = dev()
        .args(["map", "tests/run/module_reexport/lib/mid.octo"])
        .output()
        .expect("map starts");
    assert_success_no_stderr(&map, "map");
    let text = String::from_utf8_lossy(&map.stdout);
    assert!(
        text.starts_with("module mid\nfile tests/run/module_reexport/lib/mid.octo\nimports:\n")
    );
    assert!(text.contains("    pub \"base.octo\"\n"));
    assert!(text.contains("  4:5 pub def doubled"));

    let show = dev()
        .args(["show", "tests/ui/ir_generic_adts/input.octo", "Box"])
        .output()
        .expect("show starts");
    assert_success_no_stderr(&show, "show");
    assert_eq!(
        String::from_utf8_lossy(&show.stdout),
        "kind=struct name=Box visibility=private type_params=[T] span=0:1:1\nfield value: T visible=private\n"
    );

    let show = dev()
        .args(["show", "tests/ui/ir_const/input.octo", "BASE"])
        .output()
        .expect("show starts");
    assert_success_no_stderr(&show, "show");
    assert_eq!(
        String::from_utf8_lossy(&show.stdout),
        "kind=const name=BASE visibility=private ty=Int span=0:1:1\nvalue=6\n"
    );

    let missing = dev()
        .args(["show", "tests/ui/ir_const/input.octo", "NOPE"])
        .output()
        .expect("show starts");
    assert_eq!(missing.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&missing.stderr)
            .contains("no declaration named `NOPE` in `tests/ui/ir_const/input.octo`")
    );

    let deps = dev()
        .args(["deps", "tests/run/module_reexport/input.octo"])
        .output()
        .expect("deps starts");
    assert_success_no_stderr(&deps, "deps");
    let expected = "\
deps tests/run/module_reexport/input.octo
modules=4
module base path=tests/run/module_reexport/lib/base.octo
module mid path=tests/run/module_reexport/lib/mid.octo
  import base
module top path=tests/run/module_reexport/lib/top.octo
  import mid
module app path=tests/run/module_reexport/input.octo
  import top
order=base,mid,top,app
";
    assert_eq!(String::from_utf8_lossy(&deps.stdout), expected);
    let second = dev()
        .args(["deps", "tests/run/module_reexport/input.octo"])
        .output()
        .expect("deps starts");
    assert_eq!(deps.stdout, second.stdout);

    let cycle = dev()
        .args(["deps", "tests/ui/import_cycle/input.octo"])
        .output()
        .expect("deps starts");
    assert_eq!(cycle.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&cycle.stderr).contains("import cycle detected: a -> b -> a"));

    let reflect = dev()
        .args(["reflect", "tests/ui/ir_const/input.octo"])
        .output()
        .expect("reflect starts");
    assert_success_no_stderr(&reflect, "reflect");
    let text = String::from_utf8_lossy(&reflect.stdout);
    assert!(text.starts_with(
        "schema: octo-reflect-v1\nmodule: <implicit>\ndeclarations: 5\ndigest: 6824ab0a0f94dda9ccb5884314f392b3\ncanonical: v:15:octo-reflect-v1;r:2:{f:6:module=s:0:;f:12:declarations=l:5:["
    ));
    assert!(text.ends_with("\n"));
    let reflect_again = dev()
        .args(["reflect", "tests/ui/ir_const/input.octo"])
        .output()
        .expect("reflect starts");
    assert_eq!(reflect.stdout, reflect_again.stdout);

    for args in [
        vec!["map"],
        vec!["map", "a", "b"],
        vec!["show"],
        vec!["show", "a"],
        vec!["reflect"],
        vec!["reflect", "a", "b"],
        vec!["deps"],
    ] {
        let output = dev().args(&args).output().expect("dev starts");
        assert_eq!(output.status.code(), Some(2), "args {args:?}");
    }
}

#[test]
fn meta_eval_command_evaluates_canonical_expressions() {
    use octo_compiler::meta::{MetaBuiltin, MetaDeclField, MetaExpr, MetaValue};

    let run = |args: &[&str]| dev().args(args).output().expect("meta-eval starts");
    let builtin = MetaExpr::Builtin {
        builtin: MetaBuiltin::Len,
        args: vec![MetaExpr::List(Vec::new())],
    };
    let builtin_text = builtin.encode_canonical();
    let output = run(&["meta-eval", "tests/ui/ir_const/input.octo", &builtin_text]);
    assert_success_no_stderr(&output, "meta-eval");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        format!(
            "schema: octo-reflect-v1\nmodule: <implicit>\nprivate: false\nvalue: {}\n",
            MetaValue::Int(0).encode_canonical()
        )
    );

    let query = MetaExpr::Decl {
        name: "main".to_string(),
        kind: None,
        field: MetaDeclField::Exists,
    };
    let query_text = query.encode_canonical();
    let public = run(&["meta-eval", "tests/ui/ir_const/input.octo", &query_text]);
    assert_success_no_stderr(&public, "meta-eval public");
    assert_eq!(
        String::from_utf8_lossy(&public.stdout),
        format!(
            "schema: octo-reflect-v1\nmodule: <implicit>\nprivate: false\nvalue: {}\n",
            MetaValue::Bool(false).encode_canonical()
        )
    );
    let private = run(&[
        "meta-eval",
        "--private",
        "tests/ui/ir_const/input.octo",
        &query_text,
    ]);
    assert_success_no_stderr(&private, "meta-eval private");
    assert_eq!(
        String::from_utf8_lossy(&private.stdout),
        format!(
            "schema: octo-reflect-v1\nmodule: <implicit>\nprivate: true\nvalue: {}\n",
            MetaValue::Bool(true).encode_canonical()
        )
    );

    let again = run(&["meta-eval", "tests/ui/ir_const/input.octo", &builtin_text]);
    assert_eq!(output.stdout, again.stdout);

    let cache_dir =
        std::env::temp_dir().join(format!("octo_dev_meta_eval_cache_{}", std::process::id()));
    let _ = fs::remove_dir_all(&cache_dir);
    let cached_run = |args: &[&str]| {
        dev()
            .env_remove("OCTO_CACHE")
            .env("OCTO_CACHE_DIR", &cache_dir)
            .args(args)
            .output()
            .expect("meta-eval cached starts")
    };
    let cached_args = [
        "meta-eval",
        "--cached",
        "tests/ui/ir_const/input.octo",
        &builtin_text,
    ];
    let first = cached_run(&cached_args);
    assert_success_no_stderr(&first, "meta-eval cached miss");
    assert_eq!(
        String::from_utf8_lossy(&first.stdout),
        format!(
            "schema: octo-reflect-v1\nmodule: <implicit>\nprivate: false\ncache: miss\nvalue: {}\n",
            MetaValue::Int(0).encode_canonical()
        )
    );
    let second = cached_run(&cached_args);
    assert_success_no_stderr(&second, "meta-eval cached hit");
    assert_eq!(
        String::from_utf8_lossy(&second.stdout),
        format!(
            "schema: octo-reflect-v1\nmodule: <implicit>\nprivate: false\ncache: hit\nvalue: {}\n",
            MetaValue::Int(0).encode_canonical()
        )
    );
    let disabled = dev()
        .env("OCTO_CACHE", "0")
        .args(&cached_args)
        .output()
        .expect("meta-eval cached disabled starts");
    assert_success_no_stderr(&disabled, "meta-eval cached disabled");
    assert_eq!(
        String::from_utf8_lossy(&disabled.stdout),
        format!(
            "schema: octo-reflect-v1\nmodule: <implicit>\nprivate: false\ncache: disabled\nvalue: {}\n",
            MetaValue::Int(0).encode_canonical()
        )
    );
    let _ = fs::remove_dir_all(&cache_dir);

    let malformed = run(&["meta-eval", "tests/ui/ir_const/input.octo", "bogus"]);
    assert_eq!(malformed.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&malformed.stderr).starts_with("error: "));

    let type_error = MetaExpr::Builtin {
        builtin: MetaBuiltin::Abs,
        args: vec![MetaExpr::Str("x".to_string())],
    };
    let failed = run(&[
        "meta-eval",
        "tests/ui/ir_const/input.octo",
        &type_error.encode_canonical(),
    ]);
    assert_eq!(failed.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&failed.stderr);
    assert!(stderr.contains("meta evaluation type error"));
    assert!(stderr.contains("abs"));

    let missing = run(&["meta-eval", "tests/missing/input.octo", &builtin_text]);
    assert_eq!(missing.status.code(), Some(1));

    for args in [
        vec!["meta-eval"],
        vec!["meta-eval", "tests/ui/ir_const/input.octo"],
        vec!["meta-eval", "a", "b", "c"],
        vec!["meta-eval", "--unknown", "a", "b"],
    ] {
        let output = dev().args(&args).output().expect("dev starts");
        assert_eq!(output.status.code(), Some(2), "args {args:?}");
    }
}

#[test]
fn meta_manifest_command_builds_canonical_manifests() {
    use octo_compiler::meta::{MetaExpr, MetaSyntax, MetaSyntaxKind, MetaSyntaxProvenance};

    let syntax = |kind| MetaSyntax {
        kind,
        provenance: MetaSyntaxProvenance::DefinitionSite,
        binders: Vec::new(),
        spans: Vec::new(),
    };
    let decl_expr = MetaExpr::Syntax(Box::new(syntax(MetaSyntaxKind::Decl)));
    let field_expr = MetaExpr::Syntax(Box::new(syntax(MetaSyntaxKind::Field)));
    let decl_request = format!("decl:{}", decl_expr.encode_canonical());
    let field_request = format!("field:{}", field_expr.encode_canonical());
    let run = |args: &[&str]| dev().args(args).output().expect("meta-manifest starts");

    let output = run(&[
        "meta-manifest",
        "tests/ui/ir_const/input.octo",
        &decl_request,
    ]);
    assert_success_no_stderr(&output, "meta-manifest");
    let report = String::from_utf8_lossy(&output.stdout);
    assert!(report.starts_with(
        "manifest: octo-meta-manifest-v1\nschema: octo-reflect-v1\nmodule: <implicit>\nschema_digest: "
    ));
    assert!(report.contains("\nexpansions: 1\n"));
    assert!(report.contains("\ndigest: "));
    assert!(report.contains("\ncanonical: v:"));
    let again = run(&[
        "meta-manifest",
        "tests/ui/ir_const/input.octo",
        &decl_request,
    ]);
    assert_eq!(output.stdout, again.stdout);

    let two = run(&[
        "meta-manifest",
        "tests/ui/ir_const/input.octo",
        &decl_request,
        &field_request,
    ]);
    assert_success_no_stderr(&two, "meta-manifest two");
    let two_report = String::from_utf8_lossy(&two.stdout);
    assert!(two_report.contains("\nexpansions: 2\n"));

    let wrong_position = format!("field:{}", decl_expr.encode_canonical());
    let failed = run(&[
        "meta-manifest",
        "tests/ui/ir_const/input.octo",
        &wrong_position,
    ]);
    assert_eq!(failed.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&failed.stderr);
    assert!(stderr.contains("splice"), "{stderr}");

    let bad_position = format!("nope:{}", decl_expr.encode_canonical());
    let bad_expr = "decl:bogus".to_string();
    for request in ["decl", bad_position.as_str(), bad_expr.as_str()] {
        let failed = run(&["meta-manifest", "tests/ui/ir_const/input.octo", request]);
        assert_eq!(failed.status.code(), Some(1), "request {request}");
    }

    let missing = run(&["meta-manifest", "tests/missing/input.octo", &decl_request]);
    assert_eq!(missing.status.code(), Some(1));

    for args in [
        vec!["meta-manifest"],
        vec!["meta-manifest", "tests/ui/ir_const/input.octo"],
        vec!["meta-manifest", "--unknown", "a", "b"],
    ] {
        let output = dev().args(&args).output().expect("dev starts");
        assert_eq!(output.status.code(), Some(2), "args {args:?}");
    }
}

#[test]
fn callers_and_reaching_tests_are_deterministic_queries() {
    let callers = dev()
        .args(["callers", "tests/run/place_assign/input.octo", "reset"])
        .output()
        .expect("callers starts");
    assert_success_no_stderr(&callers, "callers");
    let expected = "\
callers tests/run/place_assign/input.octo reset
targets=1
target def reset
callers=1
  33:5 def main -> reset
";
    assert_eq!(String::from_utf8_lossy(&callers.stdout), expected);
    let second = dev()
        .args(["callers", "tests/run/place_assign/input.octo", "reset"])
        .output()
        .expect("callers starts");
    assert_eq!(callers.stdout, second.stdout);

    let method = dev()
        .args(["callers", "tests/run/place_assign/input.octo", "bump"])
        .output()
        .expect("callers starts");
    assert_success_no_stderr(&method, "method callers");
    assert_eq!(
        String::from_utf8_lossy(&method.stdout),
        "\
callers tests/run/place_assign/input.octo bump
targets=1
target def Point.bump
callers=1
  31:7 def main -> Point.bump
"
    );

    let reaching = dev()
        .args(["reaching-tests", "tests/test/passing/input.octo", "double"])
        .output()
        .expect("reaching-tests starts");
    assert_success_no_stderr(&reaching, "reaching-tests");
    assert_eq!(
        String::from_utf8_lossy(&reaching.stdout),
        "\
reaching-tests tests/test/passing/input.octo double
targets=1
target def double
tests=1
  doubles path=double
"
    );
    let second = dev()
        .args(["reaching-tests", "tests/test/passing/input.octo", "double"])
        .output()
        .expect("reaching-tests starts");
    assert_eq!(reaching.stdout, second.stdout);

    let missing = dev()
        .args(["callers", "tests/run/place_assign/input.octo", "NOPE"])
        .output()
        .expect("callers starts");
    assert_eq!(missing.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains(
            "no callable declaration named `NOPE` in `tests/run/place_assign/input.octo`"
        )
    );

    for args in [
        vec!["callers"],
        vec!["callers", "a"],
        vec!["callers", "a", "b", "c"],
        vec!["reaching-tests"],
        vec!["reaching-tests", "a"],
        vec!["reaching-tests", "a", "b", "c"],
    ] {
        let output = dev().args(&args).output().expect("dev starts");
        assert_eq!(output.status.code(), Some(2), "args {args:?}");
    }
}

#[test]
fn usage_errors_exit_two() {
    let output = dev()
        .args(["counts", "--check", "--write"])
        .output()
        .expect("counts starts");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("cannot be combined"));

    let output = dev().arg("bogus").output().expect("dev starts");
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown command"));

    let output = dev().arg("--help").output().expect("dev starts");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("octo-dev refresh"));
    assert!(stdout.contains("octo-dev counts"));
    assert!(stdout.contains("octo-dev audit"));
    assert!(stdout.contains("octo-dev outline"));
    assert!(stdout.contains("octo-dev map"));
    assert!(stdout.contains("octo-dev show"));
    assert!(stdout.contains("octo-dev deps"));
    assert!(stdout.contains("octo-dev callers"));
    assert!(stdout.contains("octo-dev reaching-tests"));
    assert!(stdout.contains("octo-dev differential-fuzz"));
    assert!(stdout.contains("octo-dev bench save"));
    assert!(stdout.contains("octo-dev bench compare"));
}

#[test]
fn bench_save_compare_roundtrip_and_ratchet() {
    let root = repo_root();
    let scratch = root.join("scratch");
    fs::create_dir_all(&scratch).expect("scratch dir");
    let baseline = format!("scratch/devtool-bench-{}.txt", std::process::id());
    let baseline_path = root.join(&baseline);
    let _ = fs::remove_file(&baseline_path);

    let save = dev()
        .args(["bench", "save", &baseline, "examples/fib.octo", "1"])
        .output()
        .expect("bench save starts");
    assert_success_no_stderr(&save, "bench save");
    let save_text = String::from_utf8_lossy(&save.stdout);
    assert!(save_text.contains(&format!("bench save: path={baseline}")));
    assert!(save_text.contains("fixture=examples/fib.octo samples=1"));
    let baseline_text = fs::read_to_string(&baseline_path).expect("baseline written");
    let run = octo_dev::parse_bench_baseline(&baseline_text).expect("baseline parses");
    assert_eq!(run.context.fixture, "examples/fib.octo");
    assert_eq!(run.context.samples, 1);
    assert_eq!(run.metrics.len(), 6);
    assert!(baseline_text.contains("# octo bench baseline v1"));

    let compare = dev()
        .args([
            "bench",
            "compare",
            &baseline,
            "examples/fib.octo",
            "1",
            "100000",
        ])
        .output()
        .expect("bench compare starts");
    assert_success_no_stderr(&compare, "bench compare");
    let compare_text = String::from_utf8_lossy(&compare.stdout);
    assert!(compare_text.contains("summary: metrics=6 regressed=0"));
    assert!(compare_text.contains("front_resolve_ms: baseline="));

    // A zero baseline makes every positive measured median a deterministic
    // ratchet regression.
    let metrics = [
        "front_resolve_ms",
        "borrow_ms",
        "lower_ms",
        "strip_ms",
        "emit_ll_ms",
        "total_ms",
    ];
    let mut zeroed = baseline_text
        .lines()
        .map(|line| {
            metrics
                .iter()
                .find(|name| line.starts_with(&format!("{name}=")))
                .map(|name| format!("{name}=0.000"))
                .unwrap_or_else(|| line.to_string())
        })
        .collect::<Vec<_>>()
        .join("\n");
    zeroed.push('\n');
    fs::write(&baseline_path, &zeroed).expect("zeroed baseline written");
    let regressed = dev()
        .args(["bench", "compare", &baseline, "examples/fib.octo", "1", "0"])
        .output()
        .expect("bench compare starts");
    assert_eq!(regressed.status.code(), Some(1));
    let regressed_text = String::from_utf8_lossy(&regressed.stdout);
    assert!(regressed_text.contains("summary: metrics=6 regressed=6"));
    assert!(regressed_text.contains("status=regressed"));

    let _ = fs::remove_file(&baseline_path);
}

#[test]
fn legality_and_plans_commands_print_deterministic_reports() {
    let first = dev()
        .args(["legality", "tests/run/vector_run/input.octo"])
        .output()
        .expect("legality starts");
    assert_success_no_stderr(&first, "legality");
    let second = dev()
        .args(["legality", "tests/run/vector_run/input.octo"])
        .output()
        .expect("legality starts");
    assert_eq!(first.stdout, second.stdout);
    let text = String::from_utf8_lossy(&first.stdout);
    assert!(!text.is_empty());
    assert!(
        text.lines()
            .all(|line| line.contains(" vector legal causes=none @"))
    );

    let first = dev()
        .args(["plans", "tests/run/vector_run/input.octo"])
        .output()
        .expect("plans starts");
    assert_success_no_stderr(&first, "plans");
    let second = dev()
        .args(["plans", "tests/run/vector_run/input.octo"])
        .output()
        .expect("plans starts");
    assert_eq!(first.stdout, second.stdout);
    let text = String::from_utf8_lossy(&first.stdout);
    assert!(text.contains("plan octo_fn_main vector vector:"));
    assert!(text.contains("chosen=none"));
    assert!(text.contains("recipe llvm-vector alt=llvm-vector"));
    assert!(text.contains("recipe interpreter-lanes alt=interpreter-lanes"));

    let error = dev()
        .args(["legality", "tests/run/does_not_exist/input.octo"])
        .output()
        .expect("legality starts");
    assert!(!error.status.success());
    assert!(String::from_utf8_lossy(&error.stderr).contains("cannot read"));

    let error = dev().args(["plans"]).output().expect("plans starts");
    assert_eq!(error.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&error.stderr).contains("expects exactly one"));
}

#[test]
fn pass_dump_matches_corpus_and_blesses_only_tests_pass() {
    let cases = fs::read_dir(repo_root().join("tests/pass"))
        .expect("tests/pass readable")
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .collect::<Vec<_>>();
    assert!(!cases.is_empty());
    for case in &cases {
        let target = format!("tests/pass/{case}/input.octo");
        let first = dev()
            .args(["pass-dump", &target])
            .output()
            .expect("pass-dump starts");
        assert_success_no_stderr(&first, "pass-dump");
        let second = dev()
            .args(["pass-dump", &target])
            .output()
            .expect("pass-dump starts");
        assert_eq!(first.stdout, second.stdout);
        let expected = fs::read(repo_root().join(format!("tests/pass/{case}/expected.dump")))
            .expect("expected.dump readable");
        assert_eq!(first.stdout, expected, "snapshot drift for {target}");
        let text = String::from_utf8_lossy(&first.stdout);
        assert!(text.starts_with(
            "pass-run order=[constant-folding,dead-code-elimination,proved-check-elimination] steps=3 verified=true\n"
        ));
        assert!(
            text.contains(
                "machine-ir: none (standalone S2 prototype has no canonical MIR lowering)"
            )
        );
    }

    let target = "tests/pass/proved_ensures/input.octo";
    let expected_path = repo_root().join("tests/pass/proved_ensures/expected.dump");
    let before = fs::read(&expected_path).expect("expected.dump readable");
    let blessed = dev()
        .args(["pass-dump", target, "--bless"])
        .output()
        .expect("pass-dump --bless starts");
    assert_success_no_stderr(&blessed, "pass-dump --bless");
    assert_eq!(
        String::from_utf8_lossy(&blessed.stdout),
        "blessed tests/pass/proved_ensures/expected.dump\n"
    );
    assert_eq!(
        fs::read(&expected_path).expect("expected.dump readable"),
        before
    );

    let refused = dev()
        .args(["pass-dump", "tests/run/vector_run/input.octo", "--bless"])
        .output()
        .expect("pass-dump --bless starts");
    assert_eq!(refused.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("cannot bless"));

    let bad = dev()
        .args(["pass-dump"])
        .output()
        .expect("pass-dump starts");
    assert_eq!(bad.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bad.stderr).contains("expects <file> or <file> --bless"));
}

#[test]
fn legality_evidence_command_prints_deterministic_provenance() {
    let path = std::env::temp_dir().join(format!(
        "octo_dev_legality_evidence_{}.octo",
        std::process::id()
    ));
    std::fs::write(
        &path,
        "def proved(x: Int) -> Int:\n    ensures result == x\n    v: Vector[Int, 4] = [x, x, x, x]\n    return x\n\ndef main():\n    print(proved(1))\n",
    )
    .expect("write temporary source");
    let arg = path.to_string_lossy().to_string();
    let first = dev()
        .args(["legality-evidence", &arg])
        .output()
        .expect("legality-evidence starts");
    let second = dev()
        .args(["legality-evidence", &arg])
        .output()
        .expect("legality-evidence starts");
    std::fs::remove_file(&path).ok();
    assert_success_no_stderr(&first, "legality-evidence");
    assert_eq!(first.stdout, second.stdout);
    let text = String::from_utf8_lossy(&first.stdout);
    assert!(text.contains("octo_fn_proved vector legal causes=none @0:"));
    assert!(
        text.contains("  evidence octo_fn_proved ensures `result == x` verdict=proved span=0:")
    );
    assert!(text.contains("rules=linear-int-bool-solver unknown=none"));
    assert!(!text.contains(" hints="));

    let opaque_path = std::env::temp_dir().join(format!(
        "octo_dev_legality_evidence_opaque_{}.octo",
        std::process::id()
    ));
    std::fs::write(
        &opaque_path,
        "def opaque(s: Str) -> Bool:\n    ensures result == True\n    v: Vector[Int, 4] = [1, 2, 3, 4]\n    return s == \"abc\"\n\ndef main():\n    print(opaque(\"abc\"))\n",
    )
    .expect("write temporary source");
    let opaque_arg = opaque_path.to_string_lossy().to_string();
    let opaque = dev()
        .args(["legality-evidence", &opaque_arg])
        .output()
        .expect("legality-evidence starts");
    std::fs::remove_file(&opaque_path).ok();
    assert_success_no_stderr(&opaque, "legality-evidence");
    let opaque_text = String::from_utf8_lossy(&opaque.stdout);
    assert!(opaque_text.contains("verdict=unknown"));
    assert!(opaque_text.contains(
        "hints=add an explicit string length/equality `requires` or compare literal-backed strings"
    ));

    let error = dev()
        .args(["legality-evidence"])
        .output()
        .expect("legality-evidence starts");
    assert_eq!(error.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&error.stderr).contains("expects exactly one"));
}

#[test]
fn x86_64_and_differential_commands_compare_scalar_execution() {
    let path = std::env::temp_dir().join(format!("octo_dev_x86_64_{}.octo", std::process::id()));
    std::fs::write(
        &path,
        "def mix(a: Int, b: Int) -> Int:\n    return a / b * 10 + a % b\n\ndef main():\n    s: Int = 0\n    i: Int = 0\n    while i < 5:\n        s = s + i\n        i = i + 1\n    print(s)\n    print(mix(17, 5))\n    print(True != False)\n",
    )
    .expect("write temporary source");
    let arg = path.to_string_lossy().to_string();

    let first = dev()
        .args(["x86-64", &arg])
        .output()
        .expect("x86-64 starts");
    let second = dev()
        .args(["x86-64", &arg])
        .output()
        .expect("x86-64 starts");
    assert_success_no_stderr(&first, "x86-64");
    assert_eq!(first.stdout, second.stdout);
    let asm = String::from_utf8_lossy(&first.stdout);
    assert!(asm.contains(".intel_syntax noprefix"));
    assert!(asm.contains("call octo_print_int@PLT"));
    assert!(asm.contains("call octo_runtime_finish@PLT"));

    let differential = dev()
        .args(["differential", &arg])
        .output()
        .expect("differential starts");
    assert_success_no_stderr(&differential, "differential");
    let report = String::from_utf8_lossy(&differential.stdout);
    assert!(report.contains("interpreter: ok stdout=\"10\\n32\\ntrue\\n\""));
    assert!(report.contains("llvm: ok exit=0 stdout=\"10\\n32\\ntrue\\n\""));
    assert!(report.contains("owned-x86-64: ok exit=0 stdout=\"10\\n32\\ntrue\\n\""));
    assert!(report.contains("match: llvm-interpreter=true owned=true"));

    std::fs::write(
        &path,
        "def main():\n    a: Int = 1\n    b: Int = 0\n    print(a / b)\n",
    )
    .expect("write trap source");
    let trap = dev()
        .args(["differential", &arg])
        .output()
        .expect("differential starts");
    assert_success_no_stderr(&trap, "differential trap");
    let report = String::from_utf8_lossy(&trap.stdout);
    assert!(report.contains("interpreter: trap"));
    assert!(report.contains("runtime error: division by zero"));
    assert!(report.contains("match: llvm-interpreter=true owned=true"));

    std::fs::write(
        &path,
        "export \"Rust\" def heavy(a: Int, b: Int, c: Int, d: Int, e: Int, f: Int, g: Int) -> Int:\n    return a\n\ndef main():\n    print(1)\n",
    )
    .expect("write list source");
    let unsupported = dev()
        .args(["differential", &arg])
        .output()
        .expect("differential starts");
    assert_success_no_stderr(&unsupported, "differential unsupported");
    let report = String::from_utf8_lossy(&unsupported.stdout);
    assert!(report.contains("owned-x86-64: unsupported"));
    assert!(report.contains("unsupported:"));
    assert!(report.contains("match: llvm-interpreter=true owned=false"));
    std::fs::remove_file(&path).ok();

    let error = dev().args(["x86-64"]).output().expect("x86-64 starts");
    assert_eq!(error.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&error.stderr).contains("expects exactly one"));
    let error = dev()
        .args(["differential"])
        .output()
        .expect("differential starts");
    assert_eq!(error.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&error.stderr).contains("expects exactly one"));
}

#[test]
fn differential_fuzz_command_is_deterministic_and_matches_oracles() {
    let first = dev()
        .args(["differential-fuzz", "19", "2"])
        .output()
        .expect("differential-fuzz starts");
    assert_success_no_stderr(&first, "differential-fuzz");
    let second = dev()
        .args(["differential-fuzz", "19", "2"])
        .output()
        .expect("differential-fuzz starts");
    assert_eq!(first.stdout, second.stdout);
    let report = String::from_utf8_lossy(&first.stdout);
    assert!(report.contains("fuzz seed=19 cases=2"));
    assert!(report.contains("case 0: ok"));
    assert!(report.contains("case 1: ok"));
    assert!(report.contains("summary: matched=2 failed=0"));

    for args in [
        vec!["differential-fuzz"],
        vec!["differential-fuzz", "x", "2"],
        vec!["differential-fuzz", "7", "0"],
        vec!["differential-fuzz", "-1", "2"],
        vec!["differential-fuzz", "9-8", "1"],
        vec!["differential-fuzz", "--replay"],
        vec!["differential-fuzz", "--replay", "bad-token"],
    ] {
        let error = dev()
            .args(&args)
            .output()
            .expect("differential-fuzz starts");
        if args == ["differential-fuzz", "--replay", "bad-token"] {
            assert_eq!(error.status.code(), Some(1), "args: {args:?}");
        } else {
            assert_eq!(error.status.code(), Some(2), "args: {args:?}");
        }
        assert!(
            String::from_utf8_lossy(&error.stderr).contains("differential-fuzz")
                || String::from_utf8_lossy(&error.stderr).contains("invalid")
        );
    }
}

#[test]
fn differential_fuzz_covers_traits_and_patterns_families() {
    for token in [
        "octo-fuzz-v1:31:0:traits:3",
        "octo-fuzz-v1:37:0:patterns:3",
        "octo-fuzz-v1:43:0:aggregates:3",
        "octo-fuzz-v1:47:0:parallel:3",
        "octo-fuzz-v1:53:0:nested:3",
        "octo-fuzz-v1:59:0:strings:3",
        "octo-fuzz-v1:59:0:tuples:3",
        "octo-fuzz-v1:59:0:vectors:3",
        "octo-fuzz-v1:59:0:loops:3",
        "octo-fuzz-v1:59:0:operators:3",
        "octo-fuzz-v1:59:0:refs:3",
        "octo-fuzz-v1:59:0:recursion:3",
        "octo-fuzz-v1:59:0:booleans:3",
        "octo-fuzz-v1:59:0:constants:3",
        "octo-fuzz-v1:59:0:bindings:3",
        "octo-fuzz-v1:59:0:comparisons:3",
        "octo-fuzz-v1:59:0:mixed:3",
        "octo-fuzz-v1:59:0:arithmetic:3",
        "octo-fuzz-v1:59:0:lists:3",
        "octo-fuzz-v1:59:0:ownership:3",
        "octo-fuzz-v1:59:0:control:3",
        "octo-fuzz-v1:59:0:methods:3",
    ] {
        let first = dev()
            .args(["differential-fuzz", "--replay", token])
            .output()
            .expect("differential-fuzz replay starts");
        assert_success_no_stderr(&first, "differential-fuzz replay");
        let second = dev()
            .args(["differential-fuzz", "--replay", token])
            .output()
            .expect("differential-fuzz replay starts");
        assert_eq!(first.stdout, second.stdout);
        let report = String::from_utf8_lossy(&first.stdout);
        assert!(report.contains(&format!("fuzz replay={token}")));
        assert!(report.contains(&format!("case 0: ok replay={token}")));
        assert!(report.contains("summary: matched=1 failed=0"));
    }

    let error = dev()
        .args(["differential-fuzz", "--replay", "octo-fuzz-v1:1:0:nope:2"])
        .output()
        .expect("differential-fuzz replay starts");
    assert_eq!(error.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&error.stderr);
    assert!(stderr.contains("traits, patterns"), "{stderr}");
}

#[test]
fn differential_fuzz_replay_and_seed_range_are_deterministic() {
    let range = dev()
        .args(["differential-fuzz", "19-20", "1"])
        .output()
        .expect("differential-fuzz starts");
    assert_success_no_stderr(&range, "differential-fuzz range");
    let report = String::from_utf8_lossy(&range.stdout);
    assert!(report.contains("fuzz seeds=19-20 cases=1"));
    assert!(report.contains("seed 19 case 0: ok replay=octo-fuzz-v1:19:0:"));
    assert!(report.contains("seed 20 case 0: ok replay=octo-fuzz-v1:20:0:"));
    assert!(report.contains("summary: matched=2 failed=0"));

    let token = report
        .lines()
        .find_map(|line| line.split("replay=").nth(1))
        .expect("range report includes a replay token")
        .to_string();
    let replay = dev()
        .args(["differential-fuzz", "--replay", &token])
        .output()
        .expect("differential-fuzz replay starts");
    assert_success_no_stderr(&replay, "differential-fuzz replay");
    let replay_report = String::from_utf8_lossy(&replay.stdout);
    assert!(replay_report.contains(&format!("fuzz replay={token}")));
    assert!(replay_report.contains("case 0: ok replay="));
    assert!(replay_report.contains("summary: matched=1 failed=0"));

    let repeat = dev()
        .args(["differential-fuzz", "--replay", &token])
        .output()
        .expect("differential-fuzz replay starts");
    assert_eq!(replay.stdout, repeat.stdout);
}
