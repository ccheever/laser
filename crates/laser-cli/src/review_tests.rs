use crate::session::Protocol;
use laser_core::Json;

fn request(p: &mut Protocol, mut j: Json) -> Json {
    j.set("id", 1i64);
    p.handle_line(&j.to_string_compact())
}
fn send(p: &mut Protocol, s: &str) -> Json {
    request(p, Json::parse(s).unwrap())
}
fn load(p: &mut Protocol, sources: &[(&str, &str)]) -> Json {
    let mut j = Json::parse(r#"{"op":"load"}"#).unwrap();
    j.set(
        "files",
        Json::Array(
            sources
                .iter()
                .map(|(path, text)| {
                    let mut f = Json::object();
                    f.set("path", *path);
                    f.set("text", *text);
                    f
                })
                .collect(),
        ),
    );
    let r = request(p, j);
    assert_eq!(r.get("ok"), Some(&true.into()), "{r:?}");
    r
}
fn eval(p: &mut Protocol, expr: &str, root: &str, module: Option<&str>) -> Json {
    let mut j = Json::object();
    j.set("op", "eval");
    j.set("expr", expr);
    j.set("as", root);
    if let Some(m) = module {
        j.set("module", m);
    }
    request(p, j)
}
fn ok(r: &Json) {
    assert_eq!(r.get("ok"), Some(&true.into()), "{r:?}");
}

#[test]
fn review2_nominal_roots_keep_their_module_and_type_arguments() {
    let mut p = Protocol::new();
    load(
        &mut p,
        &[
            ("a/x.lsr", "object type A<T> = { n: T }"),
            ("b/x.lsr", "object type A<T> = { n: T }"),
        ],
    );
    ok(&eval(&mut p, "A<i53> { n: 42 }", "x", Some("a")));
    ok(&eval(&mut p, "x.n = 7", "mutation", Some("b")));
    let r = eval(&mut p, "x", "y", Some("b"));
    ok(&r);
    // A type from a must never become b.A just because the spelling matches.
    let r = eval(&mut p, "let wrong: A<i53> = x", "wrong", Some("b"));
    assert_eq!(r.get("ok"), Some(&false.into()), "{r:?}");
    assert!(r.to_string_compact().contains("E_TYPE_MISMATCH"));
}

#[test]
fn review2_pending_reassignment_keeps_value_and_type_together() {
    let mut p = Protocol::new();
    load(&mut p, &[("main.lsr", "fn main(caps: Caps) {}")]);
    ok(&eval(&mut p, "42", "x", None));
    let r = eval(
        &mut p,
        "let _ = await caps.clock.sleep(1)\n\"new\"",
        "x",
        None,
    );
    ok(&r);
    assert_eq!(r.get("status").and_then(Json::as_str), Some("pending"));
    let r = eval(&mut p, "x + 1", "old", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&43i64.into()));
    ok(&send(
        &mut p,
        r#"{"op":"clock","advance_ms":1,"generation":0}"#,
    ));
    let r = eval(&mut p, "x.concat(\"!\")", "new", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&"new!".into()));
}

#[test]
fn review2_modules_are_package_directories_and_default_is_root() {
    let mut p = Protocol::new();
    load(
        &mut p,
        &[
            ("a.lsr", "fn value() -> i53 { 1 }"),
            ("a/b.lsr", "fn value() -> i53 { 2 }"),
        ],
    );
    let r = eval(&mut p, "value()", "x", Some("a"));
    ok(&r);
    assert_eq!(r.get("value"), Some(&2i64.into()));
    let r = eval(&mut p, "value()", "x", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&1i64.into()));
    assert_eq!(
        eval(&mut p, "value()", "x", Some("a.lsr")).get("ok"),
        Some(&false.into())
    );
    let mut p = Protocol::new();
    load(&mut p, &[("a/b.lsr", "fn value() -> i53 { 2 }")]);
    assert_eq!(
        eval(&mut p, "value()", "x", None).get("ok"),
        Some(&false.into())
    );
}

#[test]
fn review2_generation_is_required_for_live_handles() {
    let mut p = Protocol::new();
    load(&mut p, &[("main.lsr", "fn main(caps: Caps) {}")]);
    ok(&eval(
        &mut p,
        "let _ = await caps.clock.sleep(1)\n42",
        "x",
        None,
    ));
    ok(&send(&mut p, r#"{"op":"reset"}"#));
    ok(&eval(
        &mut p,
        "let _ = await caps.clock.sleep(1)\n43",
        "x",
        None,
    ));
    for op in [
        r#"{"op":"step","task":0}"#,
        r#"{"op":"clock","advance_ms":1}"#,
        r#"{"op":"state","path":"x"}"#,
        r#"{"op":"retention","root":"*"}"#,
    ] {
        let r = send(&mut p, op);
        assert_eq!(
            r.get("code").and_then(Json::as_str),
            Some("E_DOMAIN_INVALID"),
            "{r:?}"
        );
        let mut stale = Json::parse(op).unwrap();
        stale.set("generation", 0i64);
        assert_eq!(request(&mut p, stale).get("ok"), Some(&false.into()));
    }
    ok(&send(
        &mut p,
        r#"{"op":"clock","advance_ms":1,"generation":1}"#,
    ));
}

#[test]
fn review2_retained_blocks_and_statement_tails_have_checked_values() {
    let mut p = Protocol::new();
    load(&mut p, &[("main.lsr", "fn main(caps: Caps) {}")]);
    let r = eval(&mut p, "{ 42 }", "x", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&42i64.into()));
    let r = eval(&mut p, "x + 1", "y", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&43i64.into()));
    ok(&eval(&mut p, "let n = 40 + 2", "box", None));
    let r = eval(&mut p, "box", "unit", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&Json::Null));
}

#[test]
fn review2_roots_are_free_syntax_names() {
    let mut p = Protocol::new();
    load(&mut p, &[("main.lsr", "fn main(caps: Caps) {}")]);
    ok(&eval(&mut p, "[1, 2]", "owned_root", None));
    for expr in [
        "\"owned_root\"",
        "// owned_root\n42",
        "let owned_root = 3\nowned_root + 1",
        "let f = |owned_root: i53| owned_root + 1\nf(3)",
    ] {
        ok(&eval(&mut p, expr, "result", None));
    }
    // An actual reference still observes the owned-root reuse boundary.
    assert_eq!(
        eval(&mut p, "owned_root", "result", None)
            .get("code")
            .and_then(Json::as_str),
        Some("E_UNSUPPORTED")
    );
}

#[test]
fn review2_backslash_filename_keeps_its_load_module() {
    let mut p = Protocol::new();
    load(&mut p, &[("a\\b.lsr", "fn value() -> i53 { 42 }")]);
    let r = eval(&mut p, "value()", "x", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&42i64.into()));
}

#[test]
fn review2_fakes_replace_unused_completions() {
    let mut p = Protocol::new();
    load(&mut p, &[("main.lsr", "fn main(caps: Caps) {}")]);
    ok(&send(
        &mut p,
        r#"{"op":"fakes","net":[{"status":200,"body":"old"}]}"#,
    ));
    ok(&send(
        &mut p,
        r#"{"op":"fakes","net":[{"status":201,"body":"new"}]}"#,
    ));
    let fetch = "let r = await caps.net.https_origin(\"https://example.com\").unwrap().get(\"/\")\nr.unwrap().status";
    let r = eval(&mut p, fetch, "first", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&201i64.into()));
    let r = eval(&mut p, fetch, "second", None);
    ok(&r);
    assert_eq!(r.get("status").and_then(Json::as_str), Some("pending"));
}

#[test]
fn review2_session_tests_keep_clean_closures_with_unrelated_errors() {
    let mut p = Protocol::new();
    let mut j = Json::object();
    j.set("op", "load");
    j.set("files", Json::Array(vec![Json::parse(r#"{"path":"tests.lsr","text":"fn broken() -> i53 { missing }\nfn hole() todo\ntest \"clean\" { assert true }\ntest \"invalid\" { broken() }\ntest \"hole\" { hole() }"}"#).unwrap()]));
    assert_eq!(request(&mut p, j).get("ok"), Some(&false.into()));
    let r = send(&mut p, r#"{"op":"test"}"#);
    let statuses = r
        .get("results")
        .and_then(Json::as_array)
        .unwrap_or_else(|| panic!("{r:?}"));
    assert_eq!(
        statuses
            .iter()
            .map(|t| t.get("status").and_then(Json::as_str).unwrap())
            .collect::<Vec<_>>(),
        ["passed", "incomplete", "incomplete"]
    );
    assert!(!r.get("diagnostics").unwrap().as_array().unwrap().is_empty());
}

#[test]
fn review2_private_generic_arguments_keep_identity_across_three_modules() {
    let mut p = Protocol::new();
    load(
        &mut p,
        &[
            ("a/types.lsr", "pub object type Outer<T> = { n: T }"),
            (
                "b/types.lsr",
                "import a.{Outer}\nobject type Hidden = { k: i53 }\npub fn make() -> Outer<Hidden> ! {alloc} { Outer<Hidden> { n: Hidden { k: 42 } } }",
            ),
            ("c/types.lsr", "object type Hidden = { k: string }"),
        ],
    );
    ok(&eval(&mut p, "make()", "x", Some("b")));
    let r = eval(&mut p, "x.n.k + 1", "answer", Some("c"));
    ok(&r);
    assert_eq!(r.get("value"), Some(&43i64.into()));
    let r = eval(&mut p, "x.n.k = \"wrong\"", "wrong", Some("c"));
    assert_eq!(r.get("ok"), Some(&false.into()));
    assert!(r.to_string_compact().contains("E_TYPE_MISMATCH"));
}

#[test]
fn review2_implicit_root_modules_normalized_components_and_ambiguous_directories() {
    let mut p = Protocol::new();
    load(
        &mut p,
        &[("a/b/types.lsr", "object type State = { n: i53 }")],
    );
    let r = eval(&mut p, "42", "answer", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&42i64.into()));
    ok(&eval(&mut p, "State { n: 7 }", "state", Some("a.b")));
    let r = eval(&mut p, "state.n", "answer", Some("a"));
    ok(&r);
    assert_eq!(r.get("value"), Some(&7i64.into()));
    let mut p = Protocol::new();
    load(
        &mut p,
        &[("./nested/../a\\b.lsr", "fn answer() -> i53 { 42 }")],
    );
    let r = eval(&mut p, "answer()", "answer", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&42i64.into()));
    let mut p = Protocol::new();
    load(
        &mut p,
        &[
            ("a.b/x.lsr", "fn one() -> i53 { 1 }"),
            ("a/b/x.lsr", "fn two() -> i53 { 2 }"),
        ],
    );
    let r = eval(&mut p, "42", "answer", Some("a.b"));
    assert_eq!(r.get("ok"), Some(&false.into()));
    assert!(r.to_string_compact().contains("ambiguous"));
}

#[test]
fn review2_failed_step_does_not_commit_the_old_fake_script() {
    let mut p = Protocol::new();
    load(&mut p, &[("main.lsr", "fn main(caps: Caps) {}")]);
    let r = eval(
        &mut p,
        "let r = await caps.net.https_origin(\"https://example.com\").unwrap().get(\"/\")\nr.unwrap().status",
        "response",
        None,
    );
    ok(&r);
    ok(&send(
        &mut p,
        r#"{"op":"fakes","net":[{"status":200,"body":"old"}]}"#,
    ));
    assert_eq!(
        send(&mut p, r#"{"op":"step","task":999,"generation":0}"#).get("ok"),
        Some(&false.into())
    );
    ok(&send(
        &mut p,
        r#"{"op":"fakes","net":[{"status":201,"body":"new"}]}"#,
    ));
    ok(&send(&mut p, r#"{"op":"step","task":0,"generation":0}"#));
    let r = eval(&mut p, "response", "answer", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&201i64.into()));
}

#[test]
fn review2_result_context_does_not_introduce_a_shadowing_binding() {
    let mut p = Protocol::new();
    load(&mut p, &[("main.lsr", "fn main(caps: Caps) {}")]);
    ok(&eval(&mut p, "42", "__session_result", None));
    let r = eval(&mut p, "__session_result + 1", "answer", None);
    ok(&r);
    assert_eq!(r.get("value"), Some(&43i64.into()));
    let r = eval(
        &mut p,
        "let __session_result = 40\n{ __session_result + 2 }",
        "answer",
        None,
    );
    ok(&r);
    assert_eq!(r.get("value"), Some(&42i64.into()));
}

#[test]
fn record_updates_bind_retained_bases_explicit_values_and_shorthand_names() {
    let mut p = Protocol::new();
    load(&mut p, &[("main.lsr", "object type Pair = { n: i53 }")]);
    ok(&eval(&mut p, "Pair { n: 1 }", "p", None));
    ok(&eval(&mut p, "7", "n", None));
    for expression in ["{ ..p, n: 2 }.n", "{ ..p, n: n + 1 }.n", "{ ..p, n }.n"] {
        let result = eval(&mut p, expression, "answer", None);
        ok(&result);
    }
}

#[test]
fn terminal_default_and_output_flag_precedence() {
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/conformance/items/first_program.lsr");
    for (terminal, flags, human) in [
        (false, vec![], false),
        (true, vec![], true),
        (false, vec!["--human"], true),
        (true, vec!["--json"], false),
        (true, vec!["--human", "--json"], false),
        (false, vec!["--json", "--human"], false),
    ] {
        let mut args = vec!["check".to_string(), fixture.to_string_lossy().into_owned()];
        args.extend(flags.iter().map(|s| s.to_string()));
        let (mut stdout, mut stderr) = (Vec::new(), Vec::new());
        assert_eq!(
            super::run_with_terminal_io(
                &args,
                &mut std::io::Cursor::new([]),
                &mut stdout,
                &mut stderr,
                terminal,
            ),
            0
        );
        let text = String::from_utf8(stdout).unwrap();
        assert_eq!(!text.starts_with('{'), human, "{flags:?}");
        assert_eq!(
            String::from_utf8(stderr).unwrap(),
            if human {
                ""
            } else {
                "check: 0 error(s), 0 warning(s)\n"
            }
        );
    }
}
