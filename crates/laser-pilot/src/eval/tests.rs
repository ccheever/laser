use super::*;
use crate::{eval::program::Program, sched::TaskState};
use laser_syntax::ast::*;
#[path = "test_ast.rs"]
mod test_ast;
use test_ast::Ast;

fn passed(files: &[File]) -> Vec<TestReport> {
    let reports = run_tests(files, &Tables::default(), None);
    assert!(!reports.is_empty());
    for report in &reports {
        assert_eq!(
            report.status, "passed",
            "{}: {:?}",
            report.name, report.message
        );
    }
    reports
}

#[test]
fn functions_records_enums_collections_patterns_closures_and_templates() {
    let a = Ast::default();
    let inc = a.function(
        "inc",
        &[("x", ParamMode::Inout, "i53")],
        a.block(vec![
            a.assign(a.name("x"), a.binary(BinOp::Add, a.name("x"), a.n(1))),
        ]),
    );
    let key = a.record("Key", Form::Value, &[("n", "i53")]);
    let en = a.item(ItemKind::Enum(EnumDecl {
        name: a.ident("Message"),
        generics: vec![],
        variants: vec![
            Variant {
                id: a.id(),
                span: a.span(),
                name: a.ident("Empty"),
                payload: VariantPayload::Unit,
            },
            Variant {
                id: a.id(),
                span: a.span(),
                name: a.ident("Number"),
                payload: VariantPayload::Tuple(vec![a.ty("i53")]),
            },
        ],
    }));
    let match_ = a.expr(ExprKind::Match {
        scrutinee: Box::new(a.call("Message.Number", vec![a.n(9)])),
        arms: vec![
            Arm {
                id: a.id(),
                span: a.span(),
                pat: a.pat(PatternKind::TupleStruct {
                    path: a.path("Message.Number"),
                    fields: vec![a.binding("n")],
                }),
                guard: Some(a.binary(BinOp::Gt, a.name("n"), a.n(0))),
                body: a.name("n"),
            },
            Arm {
                id: a.id(),
                span: a.span(),
                pat: a.pat(PatternKind::Wild),
                guard: None,
                body: a.n(0),
            },
        ],
    });
    let test = a.test(
        "language",
        vec![
            a.let_("x", a.n(1)),
            a.e(a.call("inc", vec![a.name("x")])),
            a.assert_eq(a.name("x"), a.n(2)),
            a.let_("k", a.construct("Key", vec![("n", a.name("x"))])),
            a.assert_eq(a.field(a.name("k"), "n"), a.n(2)),
            a.assert_eq(match_, a.n(9)),
            a.let_("xs", a.list(vec![a.n(1), a.n(2), a.n(3)])),
            a.let_(
                "ys",
                a.method(
                    a.name("xs"),
                    "map",
                    vec![a.closure(&["v"], a.binary(BinOp::Mul, a.name("v"), a.n(2)))],
                ),
            ),
            a.assert_eq(a.name("ys"), a.list(vec![a.n(2), a.n(4), a.n(6)])),
            a.e(a.method(a.name("xs"), "push", vec![a.n(4)])),
            a.assert_eq(a.index(a.name("xs"), a.n(3)), a.n(4)),
            a.let_("map", a.call("Map.empty", vec![])),
            a.e(a.method(a.name("map"), "insert", vec![a.s("z"), a.n(9)])),
            a.e(a.method(a.name("map"), "insert", vec![a.s("a"), a.n(1)])),
            a.assert_eq(
                a.method(a.name("map"), "keys", vec![]),
                a.list(vec![a.s("a"), a.s("z")]),
            ),
            a.assign(a.index(a.name("map"), a.s("a")), a.n(7)),
            a.assert_eq(a.index(a.name("map"), a.s("a")), a.n(7)),
            a.assert_eq(
                a.expr(ExprKind::Template(vec![
                    TemplatePart::Str("x=".into()),
                    TemplatePart::Expr(a.name("x")),
                ])),
                a.s("x=2"),
            ),
        ],
    );
    passed(&[a.file(vec![inc, key, en, test])]);
}

#[test]
fn loops_labels_try_and_using_unwind() {
    let a = Ast::default();
    let maybe = a.function(
        "maybe",
        &[],
        a.block(vec![
            a.using("scope", a.call("Scope.new", vec![])),
            a.e(a.expr(ExprKind::Try(Box::new(a.name("None"))))),
            a.e(a.call("Some", vec![a.n(5)])),
        ]),
    );
    let for_ = a.expr(ExprKind::For {
        spec: LoopSpec::default(),
        label: Some(a.ident("outer")),
        pat: a.binding("i"),
        iter: Box::new(a.expr(ExprKind::Range {
            lo: Box::new(a.n(0)),
            hi: Box::new(a.n(8)),
            inclusive: false,
        })),
        body: a.block(vec![
            a.e(a.expr(ExprKind::If {
                cond: Box::new(a.binary(BinOp::Eq, a.name("i"), a.n(4))),
                then: a.block(vec![a.e(a.expr(ExprKind::Loop {
                    label: None,
                    body: a.block(vec![a.e(a.expr(ExprKind::Break {
                        label: Some(a.ident("outer")),
                        value: Some(Box::new(a.n(99))),
                    }))]),
                }))]),
                else_: None,
            })),
            a.assign(
                a.name("sum"),
                a.binary(BinOp::Add, a.name("sum"), a.name("i")),
            ),
        ]),
    });
    let test = a.test(
        "control",
        vec![
            a.let_("sum", a.n(0)),
            a.assert_eq(for_, a.n(99)),
            a.assert_eq(a.name("sum"), a.n(6)),
            a.assert_eq(a.call("maybe", vec![]), a.name("None")),
        ],
    );
    let reports = passed(&[a.file(vec![maybe, test])]);
    let resources: Vec<_> = reports[0]
        .trace
        .iter()
        .filter(|j| j.get("kind").and_then(Json::as_str) == Some("resource"))
        .collect();
    assert!(
        resources
            .iter()
            .any(|j| j.get("action").and_then(Json::as_str) == Some("close"))
    );
}

#[test]
fn object_alias_reservation_and_iteration_fail_before_mutation() {
    let a = Ast::default();
    let object = a.record("Buffer", Form::Object, &[("rows", "List")]);
    let read = a.function(
        "read",
        &[
            ("rows", ParamMode::Default, "List"),
            ("callback", ParamMode::Default, "Callback"),
        ],
        a.block(vec![a.e(a.call("callback", vec![]))]),
    );
    let create = || a.construct("Buffer", vec![("rows", a.list(vec![a.n(1)]))]);
    let test = a.test(
        "reservation",
        vec![
            a.let_("o", create()),
            a.let_("alias", a.name("o")),
            a.e(a.call(
                "read",
                vec![
                    a.field(a.name("o"), "rows"),
                    a.closure(
                        &[],
                        a.method(a.field(a.name("alias"), "rows"), "push", vec![a.n(2)]),
                    ),
                ],
            )),
        ],
    );
    let iter = a.test(
        "iteration",
        vec![
            a.let_("o", create()),
            a.let_("alias", a.name("o")),
            a.e(a.expr(ExprKind::For {
                spec: LoopSpec::default(),
                label: None,
                pat: a.binding("x"),
                iter: Box::new(a.field(a.name("o"), "rows")),
                body: a.block(vec![a.e(a.method(
                    a.field(a.name("alias"), "rows"),
                    "push",
                    vec![a.n(2)],
                ))]),
            })),
        ],
    );
    let reports = run_tests(
        &[a.file(vec![object, read, test, iter])],
        &Tables::default(),
        None,
    );
    assert!(
        reports[0]
            .message
            .as_ref()
            .unwrap()
            .contains("E_ACCESS_CONFLICT"),
        "{:?}",
        reports[0]
    );
    assert!(
        reports[1]
            .message
            .as_ref()
            .unwrap()
            .contains("E_ITER_INVALIDATED"),
        "{:?}",
        reports[1]
    );
}

#[test]
fn scripted_async_fetch_sleep_scope_and_replay() {
    let a = Ast::default();
    let test = a.test(
        "async",
        vec![
            a.let_("caps", a.call("Caps.fake", vec![])),
            a.let_("net", a.field(a.name("caps"), "net")),
            a.let_("clock", a.field(a.name("caps"), "clock")),
            a.using("scope", a.call("Scope.new", vec![])),
            a.let_(
                "task",
                a.method(
                    a.name("scope"),
                    "spawn",
                    vec![a.async_(vec![
                        a.let_("response", a.await_(a.http_get(a.name("net"), "/request"))),
                        a.assert_eq(
                            a.field(a.method(a.name("response"), "unwrap", vec![]), "status"),
                            a.n(200),
                        ),
                        a.e(a.call("trace_notify", vec![a.n(1), a.s("delivered")])),
                        a.e(a.n(42)),
                    ])],
                ),
            ),
            a.e(a.await_(a.call("yield_now", vec![]))),
            a.assert_eq(
                a.method(a.name("net"), "pending", vec![]),
                a.expr(ExprKind::Cast {
                    expr: Box::new(a.n(1)),
                    ty: a.ty("size"),
                }),
            ),
            a.e(a.method(
                a.name("net"),
                "respond",
                vec![a.n(200), a.expr(ExprKind::Lit(Lit::Bytes(vec![1, 2])))],
            )),
            a.assert_eq(
                a.method(
                    a.await_(a.method(a.name("task"), "join", vec![])),
                    "unwrap",
                    vec![],
                ),
                a.n(42),
            ),
            a.let_(
                "timer",
                a.method(
                    a.name("scope"),
                    "spawn",
                    vec![a.async_(vec![a.e(a.await_(a.method(
                        a.name("clock"),
                        "sleep",
                        vec![a.n(10)],
                    )))])],
                ),
            ),
            a.e(a.await_(a.call("yield_now", vec![]))),
            a.e(a.method(a.name("clock"), "advance", vec![a.n(10)])),
            a.e(a.await_(a.method(a.name("timer"), "join", vec![]))),
        ],
    );
    let files = [a.file(vec![test])];
    let first = passed(&files);
    let second = passed(&files);
    assert_eq!(first[0].trace, second[0].trace);
    assert_eq!(
        first[0]
            .trace
            .iter()
            .filter(|j| j.get("kind").and_then(Json::as_str) == Some("notify"))
            .count(),
        1
    );
}

#[test]
fn assertion_hole_and_other_tests_report_independently() {
    let a = Ast::default();
    let mut hole = a.function("hole", &[], a.block(vec![]));
    if let ItemKind::Fn(f) = &mut hole.kind {
        f.body = FnBody::Todo(a.span());
    }
    let files = [a.file(vec![
        hole,
        a.test(
            "bad",
            vec![a.stmt(StmtKind::Assert {
                cond: a.b(false),
                message: Some(a.s("wrong listener")),
            })],
        ),
        a.test("hole", vec![a.e(a.call("hole", vec![]))]),
        a.test("good", vec![a.assert_eq(a.n(2), a.n(2))]),
    ])];
    let reports = run_tests(&files, &Tables::default(), None);
    assert_eq!(
        reports
            .iter()
            .map(|r| r.status.as_str())
            .collect::<Vec<_>>(),
        ["failed", "incomplete", "passed"]
    );
    assert!(
        reports[0]
            .message
            .as_ref()
            .unwrap()
            .contains("wrong listener")
    );
    assert_eq!(run_tests(&files, &Tables::default(), Some("good")).len(), 1);
}

#[test]
fn main_runs_and_only_top_level_values_are_traced() {
    let a = Ast::default();
    let files = [a.file(vec![a.function(
        "main",
        &[],
        a.block(vec![a.e(a.binary(BinOp::Add, a.n(40), a.n(2)))]),
    )])];
    let mut diags = Diagnostics::new();
    let report = run_main(&files, &Tables::default(), &mut diags);
    assert_eq!(report.status, "ok");
    assert!(!diags.has_errors());
    let values: Vec<_> = report
        .trace
        .iter()
        .filter(|j| j.get("kind").and_then(Json::as_str) == Some("value"))
        .collect();
    assert_eq!(values.len(), 1);
    assert_eq!(values[0].get("value").and_then(Json::as_i64), Some(42));
}

#[test]
fn depth_limit_traps_without_host_stack_overflow() {
    let a = Ast::default();
    let files = [a.file(vec![a.function(
        "recurse",
        &[],
        a.block(vec![a.e(a.call("recurse", vec![]))]),
    )])];
    let program = Arc::new(Program::new(&files, &Tables::default()));
    let def = program.names["recurse"];
    let world = World::default();
    let mut scheduler = Scheduler::new(world);
    let root = scheduler
        .spawn_root(Box::new(move |cx| {
            Evaluator::new(program, cx).run_function(def, vec![])
        }))
        .unwrap();
    scheduler.run_until_idle().unwrap();
    assert_eq!(
        scheduler.result(root).unwrap().as_ref().unwrap_err().code,
        "E_STACK_OVERFLOW"
    );
    assert!(matches!(
        scheduler.world().schedule.tasks[&root].state,
        TaskState::Done(_)
    ));
}

#[test]
fn custom_resource_close_runs_once_and_handles_return_closed() {
    let a = Ast::default();
    let counter = a.record("Counter", Form::Object, &[("n", "i53")]);
    let resource = a.item(ItemKind::Resource(ResourceDecl {
        name: a.ident("Guard"),
        generics: vec![],
        fields: vec![Field {
            id: a.id(),
            span: a.span(),
            name: a.ident("counter"),
            ty: a.ty("Counter"),
        }],
        signatures: vec![],
    }));
    let mut close = a.function(
        "close",
        &[],
        a.block(vec![a.assign(
            a.name("self.counter.n"),
            a.binary(BinOp::Add, a.name("self.counter.n"), a.n(1)),
        )]),
    );
    if let ItemKind::Fn(f) = &mut close.kind {
        f.self_param = Some(SelfParam {
            id: a.id(),
            span: a.span(),
            mode: ParamMode::Own,
        });
    }
    let implementation = a.item(ItemKind::Impl(ImplDecl {
        generics: vec![],
        trait_: None,
        for_type: a.ty("Guard"),
        items: vec![ImplItem::Fn(close)],
    }));
    let test = a.test(
        "resource",
        vec![
            a.let_("counter", a.construct("Counter", vec![("n", a.n(0))])),
            a.let_(
                "h",
                a.expr(ExprKind::Block(a.block(vec![
                    a.using(
                        "guard",
                        a.construct("Guard", vec![("counter", a.name("counter"))]),
                    ),
                    a.e(a.method(a.name("guard"), "handle", vec![])),
                ]))),
            ),
            a.assert_eq(a.name("counter.n"), a.n(1)),
            a.assert_eq(
                a.method(a.name("h"), "touch", vec![]),
                a.call("Err", vec![a.name("Closed.Closed")]),
            ),
            a.using(
                "guard",
                a.construct("Guard", vec![("counter", a.name("counter"))]),
            ),
            a.e(a.method(a.name("guard"), "close", vec![])),
            a.assert_eq(a.name("counter.n"), a.n(2)),
        ],
    );
    let report = passed(&[a.file(vec![counter, resource, implementation, test])]);
    assert_eq!(
        report[0]
            .trace
            .iter()
            .filter(|j| j.get("kind").and_then(Json::as_str) == Some("resource")
                && j.get("action").and_then(Json::as_str) == Some("close")
                && j.get("id").and_then(Json::as_i64) != Some(0))
            .count(),
        2
    );
}

#[test]
fn real_ast_closure_cycle_is_visible_to_census_and_edge_break_removes_it() {
    for break_edge in [false, true] {
        let a = Ast::default();
        let object = a.record("Owner", Form::Object, &[("callback", "Callback")]);
        let mut body = vec![
            a.let_("o", a.construct("Owner", vec![("callback", a.unit())])),
            a.assign(a.name("o.callback"), a.closure(&[], a.name("o"))),
        ];
        if break_edge {
            body.push(a.assign(a.name("o.callback"), a.unit()));
        }
        body.push(a.e(a.unit()));
        let block = a.block(body);
        let program = Arc::new(Program::new(&[a.file(vec![object])], &Tables::default()));
        let mut scheduler = Scheduler::new(World::default());
        scheduler
            .spawn_root(Box::new(move |cx| {
                Evaluator::new(program, cx).run_block(&block)
            }))
            .unwrap();
        scheduler.run_until_idle().unwrap();
        let cycles = scheduler
            .world()
            .census()
            .get("unreachable_cycles")
            .and_then(Json::as_i64)
            .unwrap();
        assert_eq!(cycles, if break_edge { 0 } else { 1 });
    }
}

#[test]
fn closing_listener_b_from_a_prevents_its_delivery() {
    let a = Ast::default();
    let listener = a.record(
        "Listener",
        Form::Object,
        &[("open", "bool"), ("id", "i53"), ("on", "Callback")],
    );
    let test = a.test(
        "listener order",
        vec![
            a.let_(
                "b",
                a.construct(
                    "Listener",
                    vec![
                        ("open", a.b(true)),
                        ("id", a.n(2)),
                        (
                            "on",
                            a.closure(&[], a.call("trace_notify", vec![a.n(2), a.s("unexpected")])),
                        ),
                    ],
                ),
            ),
            a.let_(
                "a",
                a.construct(
                    "Listener",
                    vec![
                        ("open", a.b(true)),
                        ("id", a.n(1)),
                        (
                            "on",
                            a.closure(
                                &[],
                                a.expr(ExprKind::Block(a.block(vec![
                                    a.assign(a.name("b.open"), a.b(false)),
                                    a.e(a.call("trace_notify", vec![a.n(1), a.s("expected")])),
                                ]))),
                            ),
                        ),
                    ],
                ),
            ),
            a.e(a.expr(ExprKind::For {
                spec: LoopSpec::default(),
                label: None,
                pat: a.binding("listener"),
                iter: Box::new(a.list(vec![a.name("a"), a.name("b")])),
                body: a.block(vec![a.e(a.expr(ExprKind::If {
                    cond: Box::new(a.name("listener.open")),
                    then: a.block(vec![a.e(a.expr(ExprKind::Call {
                        callee: Box::new(a.name("listener.on")),
                        args: vec![],
                    }))]),
                    else_: None,
                }))]),
            })),
        ],
    );
    let reports = passed(&[a.file(vec![listener, test])]);
    let deliveries: Vec<_> = reports[0]
        .trace
        .iter()
        .filter(|j| j.get("kind").and_then(Json::as_str) == Some("notify"))
        .map(|j| j.get("listener").and_then(Json::as_i64).unwrap())
        .collect();
    assert_eq!(deliveries, [1]);
}

#[test]
fn noop_mutation_has_a_different_observation_and_wrong_listener_fails() {
    fn run(change: bool) -> Vec<Json> {
        let a = Ast::default();
        let object = a.record("State", Form::Object, &[("n", "i53")]);
        let mut stmts = vec![a.let_("o", a.construct("State", vec![("n", a.n(0))]))];
        if change {
            stmts.push(a.assign(a.name("o.n"), a.n(1)));
        }
        stmts.push(a.e(a.call("trace_value", vec![a.name("o")])));
        let reports = passed(&[a.file(vec![object, a.test("mutator", stmts)])]);
        reports.into_iter().next().unwrap().trace
    }
    assert_ne!(run(false), run(true));
    let a = Ast::default();
    let object = a.record("State", Form::Object, &[("n", "i53")]);
    let test = a.test(
        "seeded wrong listener",
        vec![
            a.let_("o", a.construct("State", vec![("n", a.n(0))])),
            a.let_(
                "listener",
                a.closure(
                    &[],
                    a.expr(ExprKind::Block(
                        a.block(vec![a.assign(a.name("o.n"), a.n(2))]),
                    )),
                ),
            ),
            a.e(a.call("listener", vec![])),
            a.assert_eq(a.name("o.n"), a.n(1)),
        ],
    );
    let reports = run_tests(&[a.file(vec![object, test])], &Tables::default(), None);
    assert_eq!(reports[0].status, "failed");
}

#[test]
fn default_derive_region_promotion_and_request_prelude_shape() {
    let a = Ast::default();
    let record = a.record(
        "Pair",
        Form::Value,
        &[("count", "i53"), ("label", "string")],
    );
    let test = a.test(
        "storage",
        vec![
            a.let_("pair", a.call("Pair.default", vec![])),
            a.assert_eq(a.name("pair.count"), a.n(0)),
            a.assert_eq(
                a.method(a.name("pair"), "display", vec![]),
                a.s("Pair { count: 0, label:  }"),
            ),
            a.let_("copy", a.method(a.name("pair"), "clone", vec![])),
            a.assert_eq(a.name("pair"), a.name("copy")),
            a.stmt(StmtKind::Region {
                name: a.ident("r"),
                body: a.block(vec![
                    a.let_(
                        "rows",
                        a.method(a.name("r"), "new", vec![a.list(vec![a.n(1), a.n(2)])]),
                    ),
                    a.assert_eq(
                        a.call("promote", vec![a.name("rows")]),
                        a.list(vec![a.n(1), a.n(2)]),
                    ),
                ]),
            }),
            a.let_(
                "request",
                a.construct(
                    "Request",
                    vec![
                        ("method", a.s("GET")),
                        ("origin", a.s("https://example.invalid")),
                        ("path", a.s("/")),
                        ("body", a.expr(ExprKind::Lit(Lit::Bytes(vec![])))),
                    ],
                ),
            ),
            a.assert_eq(a.field(a.name("request"), "method"), a.s("GET")),
        ],
    );
    // This hand-built AST predates source fixtures; prelude shapes come from sema.
    let mut diags = Diagnostics::new();
    let tables = laser_sema::check_package(&[], &mut diags);
    assert!(!diags.has_errors());
    let reports = run_tests(&[a.file(vec![record, test])], &tables, None);
    assert_eq!(reports[0].status, "passed", "{:?}", reports[0].message);
    assert!(
        reports[0]
            .trace
            .iter()
            .any(|j| j.get("kind").and_then(Json::as_str) == Some("region")
                && j.get("action").and_then(Json::as_str) == Some("exit")
                && j.get("bytes").and_then(Json::as_i64) == Some(32))
    );
}

#[test]
fn stalled_fixture_can_be_discarded_and_child_traps_invalidate_the_fixture() {
    let a = Ast::default();
    let parked = a.test(
        "parked",
        vec![
            a.let_("caps", a.call("Caps.fake", vec![])),
            a.using("scope", a.call("Scope.new", vec![])),
            a.e(a.await_(a.http_get(a.name("caps.net"), "/request"))),
        ],
    );
    let trapped = a.test(
        "child trap",
        vec![
            a.using("scope", a.call("Scope.new", vec![])),
            a.let_(
                "t",
                a.method(
                    a.name("scope"),
                    "spawn",
                    vec![a.async_(vec![a.stmt(StmtKind::Assert {
                        cond: a.b(false),
                        message: Some(a.s("child failed")),
                    })])],
                ),
            ),
            a.e(a.await_(a.call("yield_now", vec![]))),
        ],
    );
    let reports = run_tests(&[a.file(vec![parked, trapped])], &Tables::default(), None);
    assert!(
        reports[0]
            .message
            .as_ref()
            .unwrap()
            .contains("E_ASYNC_STALLED")
    );
    assert_eq!(reports[1].status, "failed");
    assert!(
        reports[1]
            .message
            .as_ref()
            .unwrap()
            .contains("child failed")
    );
}

fn definition(
    name: &str,
    kind: laser_sema::DefKind,
    node: Option<laser_core::NodeId>,
) -> laser_sema::DefInfo {
    laser_sema::DefInfo {
        kind,
        name: name.into(),
        span: None,
        node,
        parent: None,
        is_pub: false,
        form: None,
        builtin: None,
        param_mode: None,
        mutable: true,
        state: Some(laser_sema::ItemState::Complete),
    }
}

#[test]
fn checked_moves_captures_and_intrinsic_resolution_are_used() {
    use laser_sema::tables::{CaptureMode, ClosureInfo, MethodRes};
    use laser_sema::types::EffectSet;
    let a = Ast::default();
    let mut tables = Tables::default();
    let x = tables.add_def(definition("x", laser_sema::DefKind::Local, None));
    let callback = a.closure(
        &[],
        a.expr(ExprKind::Block(
            a.block(vec![a.assign(a.name("x"), a.n(3))]),
        )),
    );
    tables.closures.insert(
        callback.id,
        ClosureInfo {
            captures: vec![(x, CaptureMode::View)],
            escaping: false,
            effects: EffectSet::empty(),
        },
    );
    let mut len_def = definition("unrelated_name", laser_sema::DefKind::Fn, None);
    len_def.builtin = Some("list.len".into());
    let len = tables.add_def(len_def);
    let count = a.method(a.name("xs"), "count", vec![]);
    tables.methods.insert(
        count.id,
        MethodRes {
            fn_def: len,
            generic_args: vec![],
            frozen_depth: 0,
            self_mode: Some(ParamMode::Default),
        },
    );
    let borrowed = a.test(
        "checked facts",
        vec![
            a.let_("x", a.n(0)),
            a.let_("callback", callback),
            a.e(a.call("callback", vec![])),
            a.assert_eq(a.name("x"), a.n(3)),
            a.let_("xs", a.list(vec![a.n(1)])),
            a.assert_eq(
                count,
                a.expr(ExprKind::Cast {
                    expr: Box::new(a.n(1)),
                    ty: a.ty("size"),
                }),
            ),
        ],
    );
    let moved = a.name("xs");
    tables.moves.insert(moved.id);
    let invalid = a.test(
        "moved",
        vec![
            a.let_("xs", a.list(vec![a.n(1)])),
            a.let_("ys", moved),
            a.e(a.method(a.name("xs"), "len", vec![])),
        ],
    );
    let reports = run_tests(&[a.file(vec![borrowed, invalid])], &tables, None);
    assert_eq!(reports[0].status, "passed", "{:?}", reports[0]);
    assert!(
        reports[1]
            .message
            .as_ref()
            .unwrap()
            .contains("E_USE_AFTER_MOVE")
    );
}

#[test]
fn assignment_reinitializes_a_moved_indexed_leaf_without_reading_it() {
    // The checker rejects source-level moves out of indexed places. Exercise
    // the runtime's defensive contract with an explicit move fact instead.
    let a = Ast::default();
    let moved = a.index(a.name("xs"), a.n(0));
    let mut tables = Tables::default();
    tables.moves.insert(moved.id);
    let test = a.test(
        "reinitialize moved index",
        vec![
            a.let_("xs", a.list(vec![a.list(vec![a.n(1)])])),
            a.let_("taken", moved),
            a.assign(a.index(a.name("xs"), a.n(0)), a.list(vec![a.n(2)])),
            a.assert_eq(a.name("xs"), a.list(vec![a.list(vec![a.n(2)])])),
            a.assert_eq(a.name("taken"), a.list(vec![a.n(1)])),
        ],
    );
    let reports = run_tests(&[a.file(vec![test])], &tables, None);
    assert_eq!(reports[0].status, "passed", "{:?}", reports[0]);
}

#[test]
fn compound_assignment_read_trap_has_the_target_span() {
    let a = Ast::default();
    let moved = a.index(a.name("xs"), a.n(0));
    let mut tables = Tables::default();
    tables.moves.insert(moved.id);
    let mut target = a.index(a.name("xs"), a.n(0));
    target.span = Span::new(FileId(0), 20, 25);
    let target_span = target.span;
    let test = a.test(
        "read moved index",
        vec![
            a.let_("xs", a.list(vec![a.n(1)])),
            a.let_("taken", moved),
            a.stmt(StmtKind::Assign {
                target,
                op: Some(BinOp::Add),
                value: a.n(2),
            }),
        ],
    );
    let reports = run_tests(&[a.file(vec![test])], &tables, None);
    assert_eq!(reports[0].status, "trap");
    assert!(
        reports[0]
            .message
            .as_ref()
            .unwrap()
            .contains("E_USE_AFTER_MOVE")
    );
    assert_eq!(reports[0].span, Some(target_span));
}

#[test]
fn checked_signature_modes_and_cleanups_override_fallback_facts() {
    use laser_sema::{
        Ty,
        tables::FnSig,
        types::{EffectSet, IntKind},
    };
    let a = Ast::default();
    let function = a.function(
        "change",
        &[("x", ParamMode::Default, "i53")],
        a.block(vec![a.assign(a.name("x"), a.n(7))]),
    );
    let mut tables = Tables::default();
    let def = tables.add_def(definition(
        "change",
        laser_sema::DefKind::Fn,
        Some(function.id),
    ));
    let param = tables.add_def(definition("x", laser_sema::DefKind::Param, None));
    tables.fn_sigs.insert(
        def,
        FnSig {
            def,
            is_async: false,
            generics: vec![],
            self_mode: None,
            params: vec![(param, ParamMode::Inout, Ty::Int(IntKind::I53))],
            ret: Ty::Unit,
            effects: EffectSet::empty(),
            effects_declared: false,
            uses: vec![],
            uses_declared: false,
        },
    );
    let scope = tables.add_def(definition("scope", laser_sema::DefKind::Local, None));
    let test = a.test(
        "checked cleanup",
        vec![
            a.let_("n", a.n(0)),
            a.e(a.call("change", vec![a.name("n")])),
            a.assert_eq(a.name("n"), a.n(7)),
            a.let_("scope", a.call("Scope.new", vec![])),
        ],
    );
    if let ItemKind::Test(t) = &test.kind {
        tables.cleanups.insert(t.body.id, vec![scope]);
    }
    let reports = run_tests(&[a.file(vec![function, test])], &tables, None);
    assert_eq!(reports[0].status, "passed", "{:?}", reports[0]);
    assert!(
        reports[0]
            .trace
            .iter()
            .any(|j| j.get("kind").and_then(Json::as_str) == Some("resource")
                && j.get("action").and_then(Json::as_str) == Some("close"))
    );
}

#[test]
fn closure_parameters_hold_the_same_reservation_as_named_functions() {
    let a = Ast::default();
    let object = a.record("Buffer", Form::Object, &[("rows", "List")]);
    let test = a.test(
        "closure view",
        vec![
            a.let_(
                "o",
                a.construct("Buffer", vec![("rows", a.list(vec![a.n(1)]))]),
            ),
            a.let_(
                "f",
                a.closure(&["rows"], a.method(a.name("o.rows"), "push", vec![a.n(2)])),
            ),
            a.e(a.call("f", vec![a.name("o.rows")])),
        ],
    );
    let reports = run_tests(&[a.file(vec![object, test])], &Tables::default(), None);
    assert!(
        reports[0]
            .message
            .as_ref()
            .unwrap()
            .contains("E_ACCESS_CONFLICT")
    );
}

#[test]
fn async_functions_start_on_await_and_builtin_functions_work_as_callbacks() {
    let a = Ast::default();
    let object = a.record("State", Form::Object, &[("n", "i53")]);
    let mut function = a.function(
        "change",
        &[("o", ParamMode::Default, "State")],
        a.block(vec![a.assign(a.name("o.n"), a.n(1)), a.e(a.n(42))]),
    );
    if let ItemKind::Fn(f) = &mut function.kind {
        f.is_async = true;
    }
    let test = a.test(
        "inline future",
        vec![
            a.let_("o", a.construct("State", vec![("n", a.n(0))])),
            a.let_("future", a.call("change", vec![a.name("o")])),
            a.assert_eq(a.name("o.n"), a.n(0)),
            a.assert_eq(a.await_(a.name("future")), a.n(42)),
            a.assert_eq(a.name("o.n"), a.n(1)),
            a.let_("xs", a.list(vec![a.n(1), a.n(2)])),
            a.assert_eq(
                a.method(a.name("xs"), "map", vec![a.name("promote")]),
                a.list(vec![a.n(1), a.n(2)]),
            ),
        ],
    );
    passed(&[a.file(vec![object, function, test])]);
}

#[test]
fn builtin_responses_use_the_checked_nominal_record_identity() {
    use laser_sema::{Ty, types::IntKind};
    let a = Ast::default();
    let mut tables = Tables::default();
    let mut info = definition("Response", laser_sema::DefKind::Record, None);
    info.form = Some(Form::Frozen);
    let response = tables.add_def(info);
    tables.fields.insert(
        response,
        vec![
            ("status".into(), Ty::Int(IntKind::I53)),
            ("body".into(), Ty::Bytes),
        ],
    );
    let bytes = || a.expr(ExprKind::Lit(Lit::Bytes(vec![1, 2])));
    let test = a.test(
        "nominal response",
        vec![
            a.let_("caps", a.call("Caps.fake", vec![])),
            a.e(a.method(a.name("caps.net"), "respond", vec![a.n(200), bytes()])),
            a.let_(
                "response",
                a.method(
                    a.await_(a.http_get(a.name("caps.net"), "/fixture")),
                    "unwrap",
                    vec![],
                ),
            ),
            a.assert_eq(
                a.name("response"),
                a.construct("Response", vec![("status", a.n(200)), ("body", bytes())]),
            ),
        ],
    );
    let reports = run_tests(&[a.file(vec![test])], &tables, None);
    assert_eq!(reports[0].status, "passed", "{:?}", reports[0]);
}

#[test]
fn imported_variant_aliases_follow_checked_resolution() {
    use laser_sema::tables::Res;
    let a = Ast::default();
    let variant = Variant {
        id: a.id(),
        span: a.span(),
        name: a.ident("Number"),
        payload: VariantPayload::Tuple(vec![a.ty("i53")]),
    };
    let item = a.item(ItemKind::Enum(EnumDecl {
        name: a.ident("Message"),
        generics: vec![],
        variants: vec![variant.clone()],
    }));
    let mut tables = Tables::default();
    let en = tables.add_def(definition(
        "Message",
        laser_sema::DefKind::Enum,
        Some(item.id),
    ));
    let mut info = definition("Number", laser_sema::DefKind::Variant, Some(variant.id));
    info.parent = Some(en);
    let number = tables.add_def(info);
    let callee = a.name("Alias.Number");
    tables.resolutions.insert(callee.id, Res::Def(number));
    let constructor = a.expr(ExprKind::Call {
        callee: Box::new(callee),
        args: vec![a.n(5)],
    });
    let path = a.path("Alias.Number");
    tables.resolutions.insert(path.id, Res::Def(number));
    let matched = a.expr(ExprKind::Match {
        scrutinee: Box::new(constructor),
        arms: vec![Arm {
            id: a.id(),
            span: a.span(),
            pat: a.pat(PatternKind::TupleStruct {
                path,
                fields: vec![a.binding("n")],
            }),
            guard: None,
            body: a.name("n"),
        }],
    });
    let test = a.test("variant alias", vec![a.assert_eq(matched, a.n(5))]);
    let reports = run_tests(&[a.file(vec![item, test])], &tables, None);
    assert_eq!(reports[0].status, "passed", "{:?}", reports[0]);
}
