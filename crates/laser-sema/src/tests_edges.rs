use super::*;
#[test]
fn nested_builtin_types_and_numeric_method_families() {
    let b = B::default();
    let (t, d) = b.run(vec![b.test(
        "numbers",
        vec![
            b.let_("x", Some("size"), b.int(1)),
            b.let_(
                "checked",
                None,
                b.method(b.name("x"), "checked_add", vec![b.int(2)]),
            ),
        ],
    )]);
    clean(&d);
    let join = DefId(
        t.defs
            .iter()
            .position(|d| d.builtin.as_deref() == Some("task.join"))
            .unwrap() as u32,
    );
    let Ty::Adt { def, args } = &t.fn_sigs[&join].ret else {
        panic!()
    };
    assert_eq!(t.def(*def).name, "Future");
    let Ty::Adt { def, args } = &args[0] else {
        panic!()
    };
    assert_eq!(t.def(*def).name, "Result");
    assert_eq!(args.len(), 2);
}
#[test]
fn resource_handles_and_frozen_forward_read_only_methods() {
    let b = B::default();
    let mut close = b.fun("close", vec![], "()", vec![]);
    function(&mut close).self_param = Some(SelfParam {
        id: b.id(),
        span: b.span(),
        mode: ParamMode::Own,
    });
    function(&mut close).body = FnBody::None;
    let resource = b.item(ItemKind::Resource(ResourceDecl {
        name: b.ident("Service"),
        generics: vec![],
        fields: vec![],
        signatures: vec![close],
    }));
    let mut read = b.fun("read", vec![], "i53", vec![b.es(b.int(1))]);
    function(&mut read).self_param = Some(SelfParam {
        id: b.id(),
        span: b.span(),
        mode: ParamMode::Default,
    });
    let im = b.item(ItemKind::Impl(ImplDecl {
        generics: vec![],
        trait_: None,
        for_type: b.ty("Service"),
        items: vec![ImplItem::Fn(read)],
    }));
    let check = b.test(
        "handle",
        vec![
            b.stmt(StmtKind::Using {
                name: b.ident("owner"),
                init: b.rec("Service", vec![]),
            }),
            b.let_(
                "h",
                Some("Handle<Service>"),
                b.method(b.name("owner"), "handle", vec![]),
            ),
            b.let_(
                "value",
                Some("Result<i53,Closed>"),
                b.method(b.name("h"), "read", vec![]),
            ),
        ],
    );
    let (t, d) = b.run(vec![resource, im, check]);
    clean(&d);
    assert!(
        t.defs
            .iter()
            .any(|d| d.builtin.as_deref() == Some("resource.handle"))
    );
    let values = b.test(
        "frozen",
        vec![
            b.let_(
                "f",
                None,
                b.call("Frozen.new", vec![b.list(vec![b.int(1)])]),
            ),
            b.es(b.method(b.name("f"), "len", vec![])),
        ],
    );
    clean(&b.run(vec![values]).1);
}
#[test]
fn frozen_method_resolution_records_payload_depth() {
    let source = r#"
impl Frozen<List<i53>> {
    pub fn total(self) -> i53 ! {trap} {
        let mut n = 0
        for x in self { n += x }
        n
    }
}
fn check(inner: Frozen<List<i53>>, outer: Frozen<Frozen<List<i53>>>,
         deep: Frozen<Frozen<Frozen<List<i53>>>>) {
    let _ = inner.total()
    let _ = outer.total()
    let _ = deep.total()
    let _ = deep.len()
}
"#;
    let (tables, diagnostics) = super::parser_integration::checked(source);
    clean(&diagnostics);
    let mut depths = tables
        .methods
        .values()
        .filter(|m| tables.def(m.fn_def).name == "total")
        .map(|m| m.frozen_depth)
        .collect::<Vec<_>>();
    depths.sort();
    assert_eq!(depths, [0, 1, 2]);
    let len = tables
        .methods
        .values()
        .find(|m| tables.def(m.fn_def).builtin.as_deref() == Some("list.len"))
        .unwrap();
    assert_eq!(len.frozen_depth, 3);

    let outer_method = r#"
impl Frozen<Frozen<List<i53>>> {
    pub fn len(self) -> i53 ! {alloc, trap} {
        let inner = self.clone_payload()
        let mut n = 10
        for x in inner { n += x }
        n
    }
}
fn check_outer(outer: Frozen<Frozen<List<i53>>>) { let _ = outer.len() }
"#;
    let (tables, diagnostics) =
        super::parser_integration::checked(&format!("{source}\n{outer_method}"));
    clean(&diagnostics);
    let mut depths = tables
        .methods
        .values()
        .filter(|m| tables.def(m.fn_def).name == "len")
        .map(|m| {
            assert!(tables.def(m.fn_def).span.is_some());
            m.frozen_depth
        })
        .collect::<Vec<_>>();
    depths.sort();
    assert_eq!(depths, [0, 1]);
}

#[test]
fn cleanup_effects_and_early_try_exit_are_accounted() {
    let b = B::default();
    let mut f = b.fun(
        "scoped",
        vec![],
        "()",
        vec![b.stmt(StmtKind::Using {
            name: b.ident("s"),
            init: b.call("Scope.new", vec![]),
        })],
    );
    // Panel pass 2: implicit asynchronous cleanup requires an async function.
    function(&mut f).is_async = true;
    let (t, d) = b.run(vec![f]);
    clean(&d);
    assert!(sig(&t, "scoped").effects.contains(Effect::Async));
    let bad = b.fun(
        "try_exit",
        vec![b.param("opt", "Option<i53>", ParamMode::Own)],
        "Option<i53>",
        vec![
            b.let_("s", None, b.call("Scope.new", vec![])),
            b.let_("n", None, b.expr(ExprKind::Try(Box::new(b.name("opt"))))),
            b.es(b.method(b.name("s"), "close", vec![])),
            b.es(b.call("Some", vec![b.name("n")])),
        ],
    );
    has(&b.run(vec![bad]).1, "E_RESOURCE_UNCLOSED");
}
#[test]
fn declarations_reject_views_inside_collection_types() {
    let b = B::default();
    let bad = b.fun(
        "views",
        vec![b.param("xs", "List<[]i53>", ParamMode::Default)],
        "()",
        vec![],
    );
    has(&b.run(vec![bad]).1, "E_VIEW_STORED");
}
#[test]
fn bare_capability_in_test_requires_provision() {
    let b = B::default();
    let bad = b.test(
        "ambient",
        vec![b.es(b.method(b.name("net"), "pending", vec![]))],
    );
    has(&b.run(vec![bad]).1, "E_CAPABILITY_NOT_PROVIDED");
    let f = b.fun(
        "implicit",
        vec![],
        "size",
        vec![b.es(b.method(b.name("net"), "pending", vec![]))],
    );
    let (t, d) = b.run(vec![f]);
    clean(&d);
    assert_eq!(sig(&t, "implicit").uses, vec!["net"]);
}
#[test]
fn invalid_closure_invalidates_container_and_missing_names_have_no_type() {
    let b = B::default();
    let missing = b.name("missing");
    let id = missing.id;
    let closure = b.expr(ExprKind::Closure {
        params: vec![],
        body: Box::new(missing),
    });
    let f = b.test("invalid", vec![b.let_("f", None, closure)]);
    let (t, d) = b.run(vec![f]);
    has(&d, "E_UNRESOLVED_NAME");
    assert!(!t.types.contains_key(&id));
    assert_eq!(t.item_states[&decl(&t, "test invalid")], ItemState::Invalid);
}
#[test]
fn malformed_and_recursive_ast_reports_errors_without_panicking() {
    let b = B::default();
    let recursive = b.record(
        "Recursive",
        Some(Form::Value),
        vec![b.field("self", "Recursive")],
    );
    let missing = b.expr(ExprKind::Path(Path {
        id: b.id(),
        span: b.span(),
        segments: vec![],
    }));
    let bad = b.test(
        "broken",
        vec![
            b.es(missing),
            b.es(b.expr(ExprKind::Match {
                scrutinee: Box::new(b.int(1)),
                arms: vec![],
            })),
            b.es(b.call("Some", vec![])),
        ],
    );
    let (_, d) = b.run(vec![recursive, bad]);
    has(&d, "E_UNRESOLVED_NAME");
    has(&d, "E_NONEXHAUSTIVE_MATCH");
    has(&d, "E_ARITY");
}
#[test]
fn borrowed_pattern_payload_cannot_be_moved() {
    let b = B::default();
    let some = b.pat(PatternKind::TupleStruct {
        path: b.path("Some"),
        fields: vec![b.bindpat("xs")],
    });
    let none = b.pat(PatternKind::Path(b.path("None")));
    let arms = vec![
        Arm {
            id: b.id(),
            span: b.span(),
            pat: some,
            guard: None,
            body: b.name("xs"),
        },
        Arm {
            id: b.id(),
            span: b.span(),
            pat: none,
            guard: None,
            body: b.list(vec![]),
        },
    ];
    let bad = b.fun(
        "borrow",
        vec![b.param("opt", "Option<List<i53>>", ParamMode::Default)],
        "List<i53>",
        vec![b.es(b.expr(ExprKind::Match {
            scrutinee: Box::new(b.name("opt")),
            arms,
        }))],
    );
    has(&b.run(vec![bad]).1, "E_MOVE_OUT_OF_PLACE");
}
#[test]
fn async_function_future_rejects_borrowed_spawn_capture() {
    let b = B::default();
    let mut work = b.fun(
        "work",
        vec![b.param("view", "[]i53", ParamMode::Default)],
        "()",
        vec![],
    );
    function(&mut work).is_async = true;
    let spawn = b.fun(
        "spawn",
        vec![b.param("view", "[]i53", ParamMode::Default)],
        "()",
        vec![
            b.stmt(StmtKind::Using {
                name: b.ident("s"),
                init: b.call("Scope.new", vec![]),
            }),
            b.stmt(StmtKind::Using {
                name: b.ident("t"),
                init: b.method(
                    b.name("s"),
                    "spawn",
                    vec![b.call("work", vec![b.name("view")])],
                ),
            }),
        ],
    );
    has(&b.run(vec![work, spawn]).1, "E_CLOSURE_CAPTURES_VIEW");
}

#[test]
fn contextual_return_reinitialization_and_loop_moves() {
    let b = B::default();
    let f = b.fun(
        "size",
        vec![],
        "size",
        vec![b.es(b.expr(ExprKind::Return(Some(Box::new(b.int(1))))))],
    );
    clean(&b.run(vec![f]).1);
    let good = b.test(
        "reinitialize",
        vec![
            b.letmut("xs", None, b.list(vec![b.int(1)]), true),
            b.let_("ys", None, b.name("xs")),
            b.stmt(StmtKind::Assign {
                target: b.name("xs"),
                op: None,
                value: b.list(vec![b.int(2)]),
            }),
            b.es(b.method(b.name("xs"), "len", vec![])),
        ],
    );
    clean(&b.run(vec![good]).1);
    let bad = b.test(
        "loop moves",
        vec![
            b.let_("xs", None, b.list(vec![b.int(1)])),
            b.es(b.expr(ExprKind::Loop {
                label: None,
                body: b.block(vec![
                    b.let_("ys", None, b.name("xs")),
                    b.es(b.expr(ExprKind::Break {
                        label: None,
                        value: None,
                    })),
                ]),
            })),
            b.es(b.method(b.name("xs"), "len", vec![])),
        ],
    );
    has(&b.run(vec![bad]).1, "E_USE_AFTER_MOVE");
}
#[test]
fn builtin_def_ids_and_diagnostics_are_deterministic() {
    let b = B::default();
    let file = b.file(vec![b.test(
        "resources",
        vec![
            b.let_("a", None, b.call("Scope.new", vec![])),
            b.let_("b", None, b.call("Scope.new", vec![])),
        ],
    )]);
    let mut first = Diagnostics::new();
    let a = check_package(&[file.clone()], &mut first);
    for _ in 0..8 {
        let mut next = Diagnostics::new();
        let b = check_package(&[file.clone()], &mut next);
        assert_eq!(first.items, next.items);
        assert_eq!(
            a.defs
                .iter()
                .map(|d| (&d.name, &d.builtin))
                .collect::<Vec<_>>(),
            b.defs
                .iter()
                .map(|d| (&d.name, &d.builtin))
                .collect::<Vec<_>>()
        );
    }
}
#[test]
fn list_literal_is_borrowed_at_view_parameter() {
    let b = B::default();
    let f = b.fun(
        "view",
        vec![b.param("xs", "[]u8", ParamMode::Default)],
        "()",
        vec![],
    );
    let caller = b.test(
        "literal view",
        vec![b.es(b.call("view", vec![b.list(vec![b.int(1), b.int(2)])]))],
    );
    clean(&b.run(vec![f, caller]).1);
}

#[test]
fn explicit_region_parameter_results_remain_tied_to_callers_region() {
    let b = B::default();
    let allocate = b.fun(
        "allocate",
        vec![b.param("r", "Region", ParamMode::Default)],
        "i53 @r",
        vec![b.es(b.method(b.name("r"), "new", vec![b.int(1)]))],
    );
    let call = b.test(
        "region call",
        vec![b.stmt(StmtKind::Region {
            name: b.ident("r"),
            body: b.block(vec![
                b.let_("n", Some("i53 @r"), b.call("allocate", vec![b.name("r")])),
                b.let_("owned", Some("i53"), b.call("promote", vec![b.name("n")])),
            ]),
        })],
    );
    clean(&b.run(vec![allocate, call]).1);
}

#[test]
fn derived_default_and_explicit_capability_bounds() {
    let b = B::default();
    let mut r = b.record("Counter", Some(Form::Value), vec![b.field("n", "i53")]);
    r.attrs.push(b.attr("derive", &["Default"]));
    let t = b.test(
        "default",
        vec![b.let_(
            "counter",
            Some("Counter"),
            b.call("Counter.default", vec![]),
        )],
    );
    clean(&b.run(vec![r, t]).1);
    let mut f = b.fun(
        "limited",
        vec![],
        "size",
        vec![b.es(b.method(b.name("net"), "pending", vec![]))],
    );
    function(&mut f).uses.push(b.ident("clock"));
    has(&b.run(vec![f]).1, "E_CAPABILITY_NOT_PROVIDED");
}

#[test]
fn nested_constructor_patterns_cover_payload_combinations() {
    let b = B::default();
    let mut arms = vec![Arm {
        id: b.id(),
        span: b.span(),
        pat: b.pat(PatternKind::Path(b.path("None"))),
        guard: None,
        body: b.int(0),
    }];
    for value in [true, false] {
        arms.push(Arm {
            id: b.id(),
            span: b.span(),
            pat: b.pat(PatternKind::TupleStruct {
                path: b.path("Some"),
                fields: vec![b.pat(PatternKind::Lit(Lit::Bool(value)))],
            }),
            guard: None,
            body: b.int(1),
        });
    }
    let make = |arms| {
        b.fun(
            "nested",
            vec![b.param("x", "Option<bool>", ParamMode::Default)],
            "i53",
            vec![b.es(b.expr(ExprKind::Match {
                scrutinee: Box::new(b.name("x")),
                arms,
            }))],
        )
    };
    clean(&b.run(vec![make(arms.clone())]).1);
    arms.pop();
    let (_, d) = b.run(vec![make(arms)]);
    has(&d, "E_NONEXHAUSTIVE_MATCH");
    assert!(d.items.iter().any(|d| d.message.contains("Some(false)")));
}

#[test]
fn private_callback_effects_must_satisfy_parameter_row_after_fixpoint() {
    let b = B::default();
    let mut param = b.param("callback", "i53", ParamMode::Default);
    param.ty = b.ft(vec![], b.ty("i53"));
    let apply = b.fun(
        "apply",
        vec![param],
        "i53",
        vec![b.es(b.call("callback", vec![]))],
    );
    let work = b.fun(
        "work",
        vec![],
        "i53",
        vec![b.es(b.binary(b.int(1), BinOp::Add, b.int(2)))],
    );
    let caller = b.fun(
        "caller",
        vec![],
        "i53",
        vec![b.es(b.call("apply", vec![b.name("work")]))],
    );
    has(&b.run(vec![apply, work, caller]).1, "E_EFFECT_NOT_DECLARED");
}
