use super::*;
#[test]
fn arithmetic_context_and_independent_errors() {
    let b = B::default();
    let good = b.fun(
        "sum",
        vec![b.param("a", "size", ParamMode::Default)],
        "size",
        vec![b.es(b.binary(b.name("a"), BinOp::Add, b.int(1)))],
    );
    let a = b.fun("bad_a", vec![], "bool", vec![b.es(b.int(1))]);
    let c = b.fun("bad_c", vec![], "()", vec![b.es(b.name("missing"))]);
    let (t, d) = b.run(vec![good, a, c]);
    has(&d, "E_TYPE_MISMATCH");
    has(&d, "E_UNRESOLVED_NAME");
    assert_eq!(t.item_states[&decl(&t, "sum")], ItemState::Complete);
    assert!(sig(&t, "sum").effects.contains(Effect::Trap));
}
#[test]
fn no_implicit_conversion() {
    let b = B::default();
    let f = b.fun(
        "f",
        vec![
            b.param("a", "i64", ParamMode::Default),
            b.param("b", "i53", ParamMode::Default),
        ],
        "i64",
        vec![b.es(b.binary(b.name("a"), BinOp::Add, b.name("b")))],
    );
    has(&b.run(vec![f]).1, "E_IMPLICIT_CONVERSION");
}
#[test]
fn scope_shadowing_and_duplicate_items() {
    let b = B::default();
    let good = b.test(
        "scope",
        vec![
            b.let_("x", None, b.int(1)),
            b.es(b.expr(ExprKind::Block(b.block(vec![b.let_("x", None, b.int(2))])))),
        ],
    );
    clean(&b.run(vec![good]).1);
    let f = b.test(
        "same",
        vec![b.let_("x", None, b.int(1)), b.let_("x", None, b.int(2))],
    );
    has(&b.run(vec![f]).1, "E_SHADOW_SAME_BLOCK");
    let a = b.fun("duplicate", vec![], "()", vec![]);
    let c = b.fun("duplicate", vec![], "()", vec![]);
    has(&b.run(vec![a, c]).1, "E_DUPLICATE_DEFINITION");
}
#[test]
fn mutual_recursion_effect_fixpoint_and_public_rewrite() {
    let b = B::default();
    let a = b.fun("a", vec![], "i53", vec![b.es(b.call("b", vec![]))]);
    let c = b.fun(
        "b",
        vec![],
        "i53",
        vec![
            b.es(b.call("a", vec![])),
            b.es(b.binary(b.int(1), BinOp::Add, b.int(2))),
        ],
    );
    let (t, d) = b.run(vec![a, c]);
    clean(&d);
    assert!(sig(&t, "a").effects.contains(Effect::Trap));
    assert!(sig(&t, "b").effects.contains(Effect::Trap));
    let mut a = b.fun("public", vec![], "i53", vec![b.es(b.int(1))]);
    a.is_pub = true;
    let (_, d) = b.run(vec![a.clone()]);
    has(&d, "E_EFFECT_NOT_DECLARED");
    assert!(d.items[0].rewrite.is_some());
    function(&mut a).effects = Some(b.row(&[]));
    clean(&b.run(vec![a]).1);
    let mut a = b.fun(
        "limited",
        vec![],
        "i53",
        vec![b.es(b.binary(b.int(1), BinOp::Add, b.int(2)))],
    );
    function(&mut a).effects = Some(b.row(&[]));
    has(&b.run(vec![a]).1, "E_EFFECT_NOT_DECLARED");
}
#[test]
fn capabilities_provided_inferred_and_test_only_roots() {
    let b = B::default();
    let mut work = b.fun(
        "work",
        vec![],
        "()",
        vec![b.es(b.method(
            b.name("net"),
            "respond",
            vec![b.int(200), b.expr(ExprKind::Lit(Lit::Bytes(vec![])))],
        ))],
    );
    function(&mut work).uses = vec![b.ident("net")];
    let make = || b.let_("caps", None, b.call("Caps.fake", vec![]));
    let good = b.test(
        "provided",
        vec![
            make(),
            b.stmt(StmtKind::Provide {
                bindings: vec![ProvideBinding {
                    id: b.id(),
                    span: b.span(),
                    value: b.field_expr(b.name("caps"), "net"),
                    name: b.ident("net"),
                }],
                body: b.block(vec![b.es(b.call("work", vec![]))]),
            }),
        ],
    );
    clean(&b.run(vec![work.clone(), good]).1);
    let bad = b.test("missing", vec![b.es(b.call("work", vec![]))]);
    has(
        &b.run(vec![work.clone(), bad]).1,
        "E_CAPABILITY_NOT_PROVIDED",
    );
    let forward = b.fun("forward", vec![], "()", vec![b.es(b.call("work", vec![]))]);
    let (t, d) = b.run(vec![work, forward]);
    clean(&d);
    assert_eq!(sig(&t, "forward").uses, vec!["net"]);
    let bad = b.fun(
        "fake",
        vec![],
        "Caps",
        vec![b.es(b.call("Caps.fake", vec![]))],
    );
    has(&b.run(vec![bad]).1, "E_FORGED_CAPABILITY");
}
#[test]
fn builtin_calls_methods_and_arity() {
    let b = B::default();
    let xs = b.list(vec![b.int(1)]);
    let good = b.test(
        "list",
        vec![
            b.letmut("xs", None, xs, true),
            b.es(b.method(b.name("xs"), "push", vec![b.int(2)])),
            b.es(b.method(b.name("xs"), "len", vec![])),
        ],
    );
    let (t, d) = b.run(vec![good]);
    clean(&d);
    assert_eq!(t.methods.len(), 2);
    let bad = b.test(
        "bad",
        vec![
            b.es(b.call("yield_now", vec![b.int(1)])),
            b.es(b.expr(ExprKind::Call {
                callee: Box::new(b.int(1)),
                args: vec![],
            })),
            b.es(b.method(b.int(1), "missing", vec![])),
        ],
    );
    let (_, d) = b.run(vec![bad]);
    for c in ["E_ARITY", "E_NOT_CALLABLE", "E_NO_METHOD"] {
        has(&d, c);
    }
}
#[test]
fn records_forms_fields_and_derives() {
    let b = B::default();
    let mut record = b.record("Rows", Some(Form::Value), vec![b.field("xs", "List<i53>")]);
    record.attrs.push(b.attr("derive", &["Eq", "Clone"]));
    let f = b.fun(
        "same",
        vec![
            b.param("a", "Rows", ParamMode::Default),
            b.param("b", "Rows", ParamMode::Default),
        ],
        "bool",
        vec![b.es(b.binary(b.name("a"), BinOp::Eq, b.name("b")))],
    );
    clean(&b.run(vec![record.clone(), f]).1);
    let bad = b.test("bad", vec![b.es(b.rec("Rows", vec![("wrong", b.int(1))]))]);
    let (_, d) = b.run(vec![record, bad]);
    has(&d, "E_UNKNOWN_FIELD");
    has(&d, "E_MISSING_FIELD");
    let r = b.record("Default", None, vec![]);
    let (t, d) = b.run(vec![r.clone()]);
    clean(&d);
    assert_eq!(t.def(decl(&t, "Default")).form, Some(Form::Object));
    let mut file = b.file(vec![r]);
    file.profile = Some(b.attr("profile", &["systems"]));
    let mut d = Diagnostics::new();
    let t = check_package(&[file], &mut d);
    clean(&d);
    assert_eq!(t.def(decl(&t, "Default")).form, Some(Form::Value));
}
#[test]
fn generic_bounds_and_local_inference() {
    let b = B::default();
    let mut f = b.fun(
        "eq",
        vec![
            b.param("a", "T", ParamMode::Default),
            b.param("b", "T", ParamMode::Default),
        ],
        "bool",
        vec![b.es(b.binary(b.name("a"), BinOp::Eq, b.name("b")))],
    );
    function(&mut f).generics = vec![b.generic("T", &["Eq"])];
    let test = b.test(
        "generic",
        vec![b.es(b.call("eq", vec![b.int(1), b.int(2)]))],
    );
    clean(&b.run(vec![f.clone(), test]).1);
    function(&mut f).generics = vec![b.generic("T", &[])];
    has(&b.run(vec![f]).1, "E_MISSING_BOUND");
    let bad = b.test("infer", vec![b.let_("xs", None, b.list(vec![]))]);
    has(&b.run(vec![bad]).1, "E_CANNOT_INFER");
    let good = b.test(
        "infer",
        vec![b.let_("xs", Some("List<i53>"), b.list(vec![]))],
    );
    clean(&b.run(vec![good]).1);
}
#[test]
fn try_await_and_loop_boundaries() {
    let b = B::default();
    let good = b.fun(
        "option",
        vec![b.param("v", "Option<i53>", ParamMode::Own)],
        "Option<i53>",
        vec![
            b.let_("x", None, b.expr(ExprKind::Try(Box::new(b.name("v"))))),
            b.es(b.call("Some", vec![b.name("x")])),
        ],
    );
    clean(&b.run(vec![good]).1);
    let bad = b.fun(
        "bad",
        vec![],
        "()",
        vec![
            b.es(b.expr(ExprKind::Try(Box::new(b.int(1))))),
            b.es(b.expr(ExprKind::Await(Box::new(b.call("yield_now", vec![]))))),
            b.es(b.expr(ExprKind::Break {
                label: None,
                value: None,
            })),
        ],
    );
    let (_, d) = b.run(vec![bad]);
    for c in [
        "E_INVALID_TRY",
        "E_AWAIT_OUTSIDE_ASYNC",
        "E_BREAK_OUTSIDE_LOOP",
    ] {
        has(&d, c);
    }
    let good = b.test(
        "await",
        vec![b.let_(
            "result",
            None,
            b.expr(ExprKind::Await(Box::new(b.call("yield_now", vec![])))),
        )],
    );
    clean(&b.run(vec![good]).1);
    let good = b.fun(
        "looping",
        vec![],
        "i53",
        vec![b.es(b.expr(ExprKind::Loop {
            label: None,
            body: b.block(vec![b.es(b.expr(ExprKind::Break {
                label: None,
                value: Some(Box::new(b.int(3))),
            }))]),
        }))],
    );
    clean(&b.run(vec![good]).1);
}
#[test]
fn enum_exhaustiveness_and_guards() {
    let b = B::default();
    let en = b.item(ItemKind::Enum(EnumDecl {
        name: b.ident("Link"),
        generics: vec![],
        variants: ["Online", "Offline", "SignedOut", "Ended"]
            .iter()
            .map(|n| Variant {
                id: b.id(),
                span: b.span(),
                name: b.ident(n),
                payload: if *n == "Ended" {
                    VariantPayload::Record(vec![b.field("reason", "string")])
                } else {
                    VariantPayload::Unit
                },
            })
            .collect(),
    }));
    let arms = || {
        ["Online", "Offline", "SignedOut", "Ended"]
            .iter()
            .map(|n| Arm {
                id: b.id(),
                span: b.span(),
                pat: b.pat(if *n == "Ended" {
                    PatternKind::Record {
                        path: Some(b.path("Link.Ended")),
                        fields: vec![],
                        rest: true,
                    }
                } else {
                    PatternKind::Path(b.path(&format!("Link.{n}")))
                }),
                guard: None,
                body: b.int(1),
            })
            .collect::<Vec<_>>()
    };
    let make = |arms| {
        b.fun(
            "state",
            vec![b.param("x", "Link", ParamMode::Default)],
            "i53",
            vec![b.es(b.expr(ExprKind::Match {
                scrutinee: Box::new(b.name("x")),
                arms,
            }))],
        )
    };
    clean(&b.run(vec![en.clone(), make(arms())]).1);
    let mut missing = arms();
    missing.pop();
    let (_, d) = b.run(vec![en.clone(), make(missing)]);
    has(&d, "E_NONEXHAUSTIVE_MATCH");
    assert!(d.items.iter().any(|d| d.message.contains("Link.Ended")));
    let mut guarded = arms();
    guarded[0].guard = Some(b.bool(true));
    has(&b.run(vec![en, make(guarded)]).1, "E_NONEXHAUSTIVE_MATCH");
}
#[test]
fn module_visibility_imports_and_forward_names() {
    let b = B::default();
    let mut item = b.fun("value", vec![], "i53", vec![b.es(b.int(1))]);
    item.is_pub = true;
    let mut a = b.file(vec![item.clone()]);
    a.file = FileId(1);
    let import = b.item(ItemKind::Import(ImportDecl {
        module: vec![b.ident("a")],
        kind: ImportKind::Names(vec![b.ident("value")]),
    }));
    let caller = b.fun("caller", vec![], "i53", vec![b.es(b.call("value", vec![]))]);
    let c = b.file(vec![import, caller]);
    function(&mut a.items[0]).effects = Some(b.row(&[]));
    let mut d = Diagnostics::new();
    check_package_with_paths(
        &[a.clone(), c.clone()],
        &[
            (FileId(1), "a/one.lsr".into()),
            (FileId(0), "b/two.lsr".into()),
        ],
        &mut d,
    );
    clean(&d);
    a.items[0].is_pub = false;
    let mut d = Diagnostics::new();
    check_package_with_paths(
        &[a, c],
        &[
            (FileId(1), "a/one.lsr".into()),
            (FileId(0), "b/two.lsr".into()),
        ],
        &mut d,
    );
    has(&d, "E_PRIVATE_ITEM");
}
#[test]
fn holes_and_main_signature() {
    let b = B::default();
    let mut hole = b.fun("hole", vec![], "i53", vec![]);
    function(&mut hole).body = FnBody::Todo(b.span());
    let call = b.fun("call", vec![], "i53", vec![b.es(b.call("hole", vec![]))]);
    let (t, d) = b.run(vec![hole, call]);
    clean(&d);
    assert_eq!(t.item_states[&decl(&t, "call")], ItemState::Incomplete);
    let bad = b.fun("main", vec![], "()", vec![]);
    has(&b.run(vec![bad]).1, "E_TYPE_MISMATCH");
    let good = b.fun(
        "main",
        vec![b.param("caps", "Caps", ParamMode::Default)],
        "Result<(),NetError>",
        vec![b.es(b.call("Ok", vec![b.unit()]))],
    );
    let (t, d) = b.run(vec![good]);
    clean(&d);
    assert!(t.main.is_some());
}
