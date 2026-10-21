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
                        a.let_(
                            "response",
                            a.await_(a.method(a.name("net"), "fetch", vec![a.s("request")])),
                        ),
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
    let mut world = World::default();
    world.call_limit = 20;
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
