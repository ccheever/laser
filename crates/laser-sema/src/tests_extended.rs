use super::*;
#[test]
fn contextual_closures_propagate_effects_and_resolve_every_type() {
    let b = B::default();
    let callback = b.expr(ExprKind::Closure {
        params: vec![ClosureParam {
            id: b.id(),
            span: b.span(),
            name: b.ident("x"),
            ty: None,
        }],
        body: Box::new(b.binary(b.name("x"), BinOp::Add, b.int(1))),
    });
    let mapped = b.method(b.name("xs"), "map", vec![callback]);
    let mut f = b.fun(
        "mapped",
        vec![b.param("xs", "List<i53>", ParamMode::Default)],
        "List<i53>",
        vec![b.es(mapped)],
    );
    let (t, d) = b.run(vec![f.clone()]);
    clean(&d);
    assert!(sig(&t, "mapped").effects.contains(Effect::Alloc));
    assert!(sig(&t, "mapped").effects.contains(Effect::Trap));
    assert!(t.types.values().all(|t| !crate::infer::unresolved(t)));
    assert!(
        t.fn_sigs
            .values()
            .all(|s| !crate::infer::unresolved(&s.ret))
    );
    function(&mut f).effects = Some(b.row(&["alloc"]));
    has(&b.run(vec![f]).1, "E_EFFECT_NOT_DECLARED");
}
#[test]
fn effect_variable_instantiates_from_callback() {
    let b = B::default();
    let mut fn_ty = b.ft(vec![b.ty("i53")], b.ty("i53"));
    let mut row = b.row(&[]);
    row.plus.push(b.ident("E"));
    if let TypeKind::Fn { effects, .. } = &mut fn_ty.kind {
        *effects = Some(row.clone());
    }
    let mut param = b.param("f", "i53", ParamMode::Default);
    param.ty = fn_ty;
    let mut apply = b.fun(
        "apply",
        vec![param],
        "i53",
        vec![b.es(b.call("f", vec![b.int(1)]))],
    );
    function(&mut apply).generics.push(b.generic("E", &[]));
    function(&mut apply).effects = Some(row);
    let callback = b.expr(ExprKind::Closure {
        params: vec![ClosureParam {
            id: b.id(),
            span: b.span(),
            name: b.ident("x"),
            ty: None,
        }],
        body: Box::new(b.binary(b.name("x"), BinOp::Add, b.int(1))),
    });
    let caller = b.fun(
        "caller",
        vec![],
        "i53",
        vec![b.es(b.call("apply", vec![callback]))],
    );
    let (t, d) = b.run(vec![apply, caller]);
    clean(&d);
    assert!(sig(&t, "caller").effects.contains(Effect::Trap));
    assert!(sig(&t, "caller").effects.vars.is_empty());
}
#[test]
fn latent_closure_and_async_effects_are_not_dropped() {
    let b = B::default();
    let mut io = b.fun("io", vec![], "()", vec![]);
    function(&mut io).effects = Some(b.row(&["io"]));
    function(&mut io).body = FnBody::Todo(b.span());
    let closure = || {
        b.expr(ExprKind::Closure {
            params: vec![],
            body: Box::new(b.call("io", vec![])),
        })
    };
    let unused = b.fun("unused", vec![], "()", vec![b.let_("f", None, closure())]);
    let used = b.fun(
        "used",
        vec![],
        "()",
        vec![b.let_("f", None, closure()), b.es(b.call("f", vec![]))],
    );
    let (t, d) = b.run(vec![io.clone(), unused, used]);
    clean(&d);
    assert!(!sig(&t, "unused").effects.contains(Effect::Io));
    assert!(sig(&t, "used").effects.contains(Effect::Io));
    assert_eq!(t.item_states[&decl(&t, "used")], ItemState::Incomplete);
    let future = b.expr(ExprKind::Async(b.block(vec![b.es(b.call("io", vec![]))])));
    let mut caller = b.fun(
        "caller",
        vec![],
        "()",
        vec![b.es(b.expr(ExprKind::Await(Box::new(future))))],
    );
    function(&mut caller).is_async = true;
    let (t, d) = b.run(vec![io, caller]);
    clean(&d);
    assert!(sig(&t, "caller").effects.contains(Effect::Io));
}
#[test]
fn templates_require_display() {
    let b = B::default();
    let value = b.record("Item", Some(Form::Value), vec![b.field("n", "i53")]);
    let f = b.fun(
        "format",
        vec![b.param("x", "Item", ParamMode::Default)],
        "string",
        vec![b.es(b.expr(ExprKind::Template(vec![
            TemplatePart::Str("value ".into()),
            TemplatePart::Expr(b.name("x")),
        ])))],
    );
    has(&b.run(vec![value.clone(), f.clone()]).1, "E_MISSING_BOUND");
    let mut derived = value;
    derived.attrs.push(b.attr("derive", &["Display"]));
    clean(&b.run(vec![derived, f]).1);
    let f = b.fun(
        "text",
        vec![],
        "string",
        vec![b.es(b.expr(ExprKind::Template(vec![TemplatePart::Expr(
            b.string("ready"),
        )])))],
    );
    clean(&b.run(vec![f]).1);
}
#[test]
fn inherent_methods_self_generic_types_and_mutation() {
    let b = B::default();
    let record = b.record("Counter", Some(Form::Object), vec![b.field("value", "i53")]);
    let mut method = b.fun(
        "bump",
        vec![],
        "()",
        vec![b.stmt(StmtKind::Assign {
            target: b.field_expr(b.name("self"), "value"),
            op: Some(BinOp::Add),
            value: b.int(1),
        })],
    );
    function(&mut method).self_param = Some(SelfParam {
        id: b.id(),
        span: b.span(),
        mode: ParamMode::Default,
    });
    let im = b.item(ItemKind::Impl(ImplDecl {
        generics: vec![],
        trait_: None,
        for_type: b.ty("Counter"),
        items: vec![ImplItem::Fn(method)],
    }));
    let caller = b.test(
        "counter",
        vec![
            b.let_("counter", None, b.rec("Counter", vec![("value", b.int(0))])),
            b.es(b.method(b.name("counter"), "bump", vec![])),
        ],
    );
    let (t, d) = b.run(vec![record, im, caller]);
    clean(&d);
    assert!(t.methods.values().any(|r| t.def(r.fn_def).name == "bump"));
}
#[test]
fn boolean_option_result_and_integer_coverage() {
    let b = B::default();
    let make = |ty: &str, patterns: Vec<Pattern>| {
        b.fun(
            "matchit",
            vec![b.param("x", ty, ParamMode::Default)],
            "i53",
            vec![
                b.es(b.expr(ExprKind::Match {
                    scrutinee: Box::new(b.name("x")),
                    arms: patterns
                        .into_iter()
                        .map(|p| Arm {
                            id: b.id(),
                            span: b.span(),
                            pat: p,
                            guard: None,
                            body: b.int(1),
                        })
                        .collect(),
                })),
            ],
        )
    };
    clean(
        &b.run(vec![make(
            "bool",
            vec![
                b.pat(PatternKind::Lit(Lit::Bool(true))),
                b.pat(PatternKind::Lit(Lit::Bool(false))),
            ],
        )])
        .1,
    );
    has(
        &b.run(vec![make(
            "bool",
            vec![b.pat(PatternKind::Lit(Lit::Bool(true)))],
        )])
        .1,
        "E_NONEXHAUSTIVE_MATCH",
    );
    clean(
        &b.run(vec![make(
            "Option<i53>",
            vec![
                b.pat(PatternKind::Path(b.path("None"))),
                b.pat(PatternKind::TupleStruct {
                    path: b.path("Some"),
                    fields: vec![b.bindpat("v")],
                }),
            ],
        )])
        .1,
    );
    clean(
        &b.run(vec![make(
            "Result<i53,string>",
            vec![
                b.pat(PatternKind::TupleStruct {
                    path: b.path("Ok"),
                    fields: vec![b.bindpat("v")],
                }),
                b.pat(PatternKind::TupleStruct {
                    path: b.path("Err"),
                    fields: vec![b.bindpat("e")],
                }),
            ],
        )])
        .1,
    );
    has(
        &b.run(vec![make(
            "i53",
            vec![b.pat(PatternKind::Range {
                lo: 0,
                hi: 9,
                inclusive: true,
            })],
        )])
        .1,
        "E_NONEXHAUSTIVE_MATCH",
    );
    clean(
        &b.run(vec![make(
            "string",
            vec![
                b.pat(PatternKind::Lit(Lit::Str("one".into()))),
                b.pat(PatternKind::Wild),
            ],
        )])
        .1,
    );
}
#[test]
fn v0_rejects_each_unimplemented_ast_surface() {
    let b = B::default();
    let array = Type {
        id: b.id(),
        span: b.span(),
        kind: TypeKind::Array {
            len: 8,
            elem: Box::new(b.ty("u8")),
        },
    };
    let refinement = Type {
        id: b.id(),
        span: b.span(),
        kind: TypeKind::Refined {
            inner: Box::new(b.ty("i53")),
            pred: Box::new(b.bool(true)),
        },
    };
    let newtype = Type {
        id: b.id(),
        span: b.span(),
        kind: TypeKind::Newtype(Box::new(b.ty("i53"))),
    };
    let mut f = b.fun("contracts", vec![], "()", vec![]);
    function(&mut f).requires.push(b.bool(true));
    function(&mut f).ensures.push(b.bool(true));
    f.attrs.push(b.attr("target", &["native"]));
    f.attrs.push(b.attr("layout", &["c"]));
    let im = b.item(ItemKind::Impl(ImplDecl {
        generics: vec![],
        trait_: Some(b.path("Eq")),
        for_type: b.ty("i53"),
        items: vec![],
    }));
    let mut items = vec![f, im];
    for (n, t) in [
        ("Array", array),
        ("Refined", refinement),
        ("Newtype", newtype),
        ("FixedType", b.ty("Fixed<i53>")),
    ] {
        items.push(b.item(ItemKind::Type(TypeDecl {
            name: b.ident(n),
            form: None,
            generics: vec![],
            def: TypeDef::Alias(t),
        })));
    }
    let (t, d) = b.run(items);
    for name in [
        "fixed array",
        "refinement",
        "newtype",
        "requires",
        "ensures",
        "#[target]",
        "#[layout]",
        "impl Trait for",
        "Fixed",
    ] {
        assert!(
            d.items
                .iter()
                .any(|d| d.code == "E_UNSUPPORTED" && d.message.contains(name)),
            "missing unsupported {name}: {d:?}"
        );
    }
    assert!(t.item_states.values().any(|s| *s == ItemState::Invalid));
}
#[test]
fn views_across_await_are_refused_but_function_handles_copy() {
    let b = B::default();
    let mut f = b.fun(
        "awaiting",
        vec![b.param("view", "[]i53", ParamMode::Default)],
        "()",
        vec![b.es(b.expr(ExprKind::Await(Box::new(b.call("yield_now", vec![])))))],
    );
    function(&mut f).is_async = true;
    has(&b.run(vec![f]).1, "E_UNSUPPORTED");
    let mut cb = b.param("f", "i53", ParamMode::Default);
    cb.ty = b.ft(vec![], b.ty("i53"));
    let mut f = b.fun("escape", vec![cb], "i53", vec![b.es(b.name("f"))]);
    function(&mut f).ret = Some(b.ft(vec![], b.ty("i53")));
    // P2: a function parameter is already a copyable managed handle.
    clean(&b.run(vec![f]).1);
}
#[test]
fn subscription_declarations_from_spec_17_1() {
    let b = B::default();
    let query = b.record("Query", Some(Form::Value), vec![b.field("text", "string")]);
    let listener = b.item(ItemKind::Type(TypeDecl {
        name: b.ident("Listener"),
        form: None,
        generics: vec![],
        def: TypeDef::Alias(b.ft(vec![b.ty("i53")], b.ty("()"))),
    }));
    let pending = b.record("PendingWrite", Some(Form::Value), vec![]);
    let link = b.item(ItemKind::Enum(EnumDecl {
        name: b.ident("Link"),
        generics: vec![],
        variants: vec![Variant {
            id: b.id(),
            span: b.span(),
            name: b.ident("Online"),
            payload: VariantPayload::Unit,
        }],
    }));
    let watch = b.record(
        "Watch",
        Some(Form::Object),
        vec![
            b.field("query", "Query"),
            b.field("generation", "i53"),
            b.field("listeners", "List<Listener>"),
        ],
    );
    let state = b.record(
        "ClientState",
        Some(Form::Object),
        vec![
            b.field("link", "Link"),
            b.field("watches", "Map<string,Watch>"),
            b.field("pending", "List<PendingWrite>"),
        ],
    );
    let client = b.record(
        "Client",
        Some(Form::Object),
        vec![
            b.field("state", "ClientState"),
            b.field("scope", "Handle<Scope>"),
            b.field("net", "Net"),
            b.field("clock", "Clock"),
        ],
    );
    let mut create = b.fun(
        "create_client",
        vec![
            b.param("scope", "Handle<Scope>", ParamMode::Default),
            b.param("net", "Net", ParamMode::Default),
            b.param("clock", "Clock", ParamMode::Default),
        ],
        "Client",
        vec![
            b.let_(
                "state",
                None,
                b.rec(
                    "ClientState",
                    vec![
                        ("link", b.name("Link.Online")),
                        ("watches", b.call("Map.empty", vec![])),
                        ("pending", b.call("List.empty", vec![])),
                    ],
                ),
            ),
            b.es(b.rec(
                "Client",
                vec![
                    ("state", b.name("state")),
                    ("scope", b.name("scope")),
                    ("net", b.name("net")),
                    ("clock", b.name("clock")),
                ],
            )),
        ],
    );
    create.is_pub = true;
    function(&mut create).effects = Some(b.row(&["alloc", "trap"]));
    let mut close = b.fun("close", vec![], "()", vec![]);
    function(&mut close).self_param = Some(SelfParam {
        id: b.id(),
        span: b.span(),
        mode: ParamMode::Own,
    });
    function(&mut close).effects = Some(b.row(&["io"]));
    function(&mut close).body = FnBody::None;
    let sub = b.item(ItemKind::Resource(ResourceDecl {
        name: b.ident("Subscription"),
        generics: vec![],
        fields: vec![],
        signatures: vec![close],
    }));
    let refusal = b.item(ItemKind::Enum(EnumDecl {
        name: b.ident("Refusal"),
        generics: vec![],
        variants: vec![Variant {
            id: b.id(),
            span: b.span(),
            name: b.ident("Closed"),
            payload: VariantPayload::Unit,
        }],
    }));
    let mut observe = b.fun(
        "observe",
        vec![
            b.param("client", "Client", ParamMode::Default),
            b.param("q", "Query", ParamMode::Own),
            b.param("on", "Listener", ParamMode::Default),
        ],
        "Result<Subscription,Refusal>",
        vec![],
    );
    observe.is_pub = true;
    function(&mut observe).effects = Some(b.row(&["io", "alloc", "trap"]));
    function(&mut observe).body = FnBody::Todo(b.span());
    let (t, d) = b.run(vec![
        query, listener, pending, link, watch, state, client, create, sub, refusal, observe,
    ]);
    clean(&d);
    assert_eq!(t.item_states[&decl(&t, "observe")], ItemState::Incomplete);
}
