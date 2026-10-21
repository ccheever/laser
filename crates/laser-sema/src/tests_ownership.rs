use super::*;
#[test]
fn moves_places_and_immutable_assignment() {
    let b = B::default();
    let bad = b.test(
        "moves",
        vec![
            b.let_("a", None, b.list(vec![b.int(1)])),
            b.let_("b", None, b.name("a")),
            b.es(b.method(b.name("a"), "len", vec![])),
        ],
    );
    has(&b.run(vec![bad]).1, "E_USE_AFTER_MOVE");
    let good = b.test(
        "clone",
        vec![
            b.let_("a", None, b.list(vec![b.int(1)])),
            b.let_("b", None, b.method(b.name("a"), "clone", vec![])),
            b.es(b.method(b.name("a"), "len", vec![])),
        ],
    );
    clean(&b.run(vec![good]).1);
    let bad = b.test(
        "place",
        vec![
            b.let_("xs", None, b.list(vec![b.list(vec![b.int(1)])])),
            b.let_(
                "x",
                None,
                b.expr(ExprKind::Index {
                    base: Box::new(b.name("xs")),
                    index: Box::new(b.int(0)),
                }),
            ),
        ],
    );
    has(&b.run(vec![bad]).1, "E_MOVE_OUT_OF_PLACE");
    let make = |mutable| {
        b.test(
            "assign",
            vec![
                b.letmut("x", None, b.int(1), mutable),
                b.stmt(StmtKind::Assign {
                    target: b.name("x"),
                    op: None,
                    value: b.int(2),
                }),
            ],
        )
    };
    has(&b.run(vec![make(false)]).1, "E_ASSIGN_IMMUTABLE");
    clean(&b.run(vec![make(true)]).1);
}
#[test]
fn frozen_and_view_containment() {
    let b = B::default();
    let object = b.record("Object", Some(Form::Object), vec![]);
    let frozen = b.record(
        "FrozenRecord",
        Some(Form::Frozen),
        vec![b.field("object", "Object")],
    );
    has(&b.run(vec![object.clone(), frozen]).1, "E_OBJECT_IN_FROZEN");
    let good = b.record(
        "FrozenRecord",
        Some(Form::Frozen),
        vec![b.field("n", "i53")],
    );
    clean(&b.run(vec![good]).1);
    let bad = b.record("ViewRecord", Some(Form::Value), vec![b.field("x", "[]i53")]);
    has(&b.run(vec![bad]).1, "E_VIEW_STORED");
    let local = b.fun(
        "view",
        vec![b.param("x", "[]i53", ParamMode::Default)],
        "()",
        vec![b.let_("local", None, b.name("x"))],
    );
    clean(&b.run(vec![local]).1);
    let test = b.test(
        "freeze",
        vec![b.es(b.call("Frozen.new", vec![b.rec("Object", vec![])]))],
    );
    has(&b.run(vec![object, test]).1, "E_OBJECT_IN_FROZEN");
}
#[test]
fn regions_return_store_and_promote() {
    let b = B::default();
    let region = |stmts| {
        b.stmt(StmtKind::Region {
            name: b.ident("r"),
            body: b.block(stmts),
        })
    };
    let val = || b.method(b.name("r"), "new", vec![b.int(1)]);
    let bad = b.fun(
        "escape",
        vec![],
        "i53",
        vec![region(vec![
            b.es(b.expr(ExprKind::Return(Some(Box::new(val()))))),
        ])],
    );
    has(&b.run(vec![bad]).1, "E_REGION_ESCAPE");
    let bad = b.test(
        "store",
        vec![
            b.letmut("x", None, b.int(0), true),
            region(vec![b.stmt(StmtKind::Assign {
                target: b.name("x"),
                op: None,
                value: val(),
            })]),
        ],
    );
    has(&b.run(vec![bad]).1, "E_REGION_ESCAPE");
    let good = b.fun(
        "promoted",
        vec![],
        "i53",
        vec![region(vec![
            b.let_("x", None, val()),
            b.es(b.expr(ExprKind::Return(Some(Box::new(
                b.call("promote", vec![b.name("x")]),
            ))))),
        ])],
    );
    clean(&b.run(vec![good]).1);
    let bad = b.test(
        "resource",
        vec![region(vec![b.let_(
            "scope",
            None,
            b.method(b.name("r"), "new", vec![b.call("Scope.new", vec![])]),
        )])],
    );
    has(&b.run(vec![bad]).1, "E_RESOURCE_IN_REGION");
}
#[test]
fn resources_using_close_and_all_paths() {
    let b = B::default();
    let using = b.test(
        "using",
        vec![b.stmt(StmtKind::Using {
            name: b.ident("scope"),
            init: b.call("Scope.new", vec![]),
        })],
    );
    let (t, d) = b.run(vec![using]);
    clean(&d);
    assert_eq!(t.cleanups.len(), 1);
    let closed = b.test(
        "closed",
        vec![
            b.let_("scope", None, b.call("Scope.new", vec![])),
            b.es(b.method(b.name("scope"), "close", vec![])),
        ],
    );
    clean(&b.run(vec![closed]).1);
    let bad = b.test(
        "leak",
        vec![b.let_("scope", None, b.call("Scope.new", vec![]))],
    );
    has(&b.run(vec![bad]).1, "E_RESOURCE_UNCLOSED");
    let bad = b.test(
        "branch",
        vec![
            b.let_("scope", None, b.call("Scope.new", vec![])),
            b.es(b.expr(ExprKind::If {
                cond: Box::new(b.bool(true)),
                then: b.block(vec![b.es(b.method(b.name("scope"), "close", vec![]))]),
                else_: Some(Box::new(b.unit())),
            })),
        ],
    );
    has(&b.run(vec![bad]).1, "E_RESOURCE_UNCLOSED");
}
#[test]
fn escaping_closures_and_async_capture() {
    let b = B::default();
    let closure = || {
        b.expr(ExprKind::Closure {
            params: vec![],
            body: Box::new(b.name("view")),
        })
    };
    let mut holder = b.record("Holder", Some(Form::Object), vec![]);
    if let ItemKind::Type(t) = &mut holder.kind {
        t.def = TypeDef::Record(vec![Field {
            id: b.id(),
            span: b.span(),
            name: b.ident("f"),
            ty: b.ft(vec![], b.ty("[]i53")),
        }]);
    }
    let f = b.fun(
        "capture",
        vec![b.param("view", "[]i53", ParamMode::Default)],
        "Holder",
        vec![b.es(b.rec("Holder", vec![("f", closure())]))],
    );
    has(&b.run(vec![holder, f]).1, "E_CLOSURE_CAPTURES_VIEW");
    let bad = b.fun(
        "spawn",
        vec![b.param("view", "[]i53", ParamMode::Default)],
        "()",
        vec![
            b.stmt(StmtKind::Using {
                name: b.ident("scope"),
                init: b.call("Scope.new", vec![]),
            }),
            b.stmt(StmtKind::Using {
                name: b.ident("task"),
                init: b.method(
                    b.name("scope"),
                    "spawn",
                    vec![b.expr(ExprKind::Async(b.block(vec![b.let_(
                        "v",
                        None,
                        b.name("view"),
                    )])))],
                ),
            }),
        ],
    );
    has(&b.run(vec![bad]).1, "E_CLOSURE_CAPTURES_VIEW");
    let good = b.test(
        "owned",
        vec![
            b.stmt(StmtKind::Using {
                name: b.ident("scope"),
                init: b.call("Scope.new", vec![]),
            }),
            b.let_("x", None, b.int(1)),
            b.stmt(StmtKind::Using {
                name: b.ident("task"),
                init: b.method(
                    b.name("scope"),
                    "spawn",
                    vec![b.expr(ExprKind::Async(b.block(vec![b.es(b.name("x"))])))],
                ),
            }),
        ],
    );
    clean(&b.run(vec![good]).1);
}
#[test]
fn ambient_authority_and_unsupported_boundaries() {
    let b = B::default();
    let c = b.item(ItemKind::Const(ConstDecl {
        name: b.ident("CAPS"),
        ty: None,
        value: b.call("Caps.fake", vec![]),
    }));
    has(&b.run(vec![c]).1, "E_AMBIENT_AUTHORITY");
    let c = b.item(ItemKind::Const(ConstDecl {
        name: b.ident("N"),
        ty: None,
        value: b.int(1),
    }));
    clean(&b.run(vec![c]).1);
    let t = b.item(ItemKind::Trait(TraitDecl {
        name: b.ident("Custom"),
        generics: vec![],
        supertraits: vec![],
        items: vec![],
    }));
    let bad = b.test(
        "unsafe",
        vec![b.es(b.expr(ExprKind::Unsafe(b.block(vec![]))))],
    );
    let (tables, d) = b.run(vec![t, bad]);
    has(&d, "E_UNSUPPORTED");
    assert!(
        tables
            .enforcement
            .iter()
            .any(|e| e.rule == "view-across-await"
                && e.mode == crate::tables::EnforcementMode::Unsupported)
    );
}
