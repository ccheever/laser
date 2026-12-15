#![allow(dead_code, unused_mut, unused_variables)]
use contract_syntax::{
    anatomy::{Anatomy, Mark, PartDecl},
    members::{Deferred, Members, MembersLine},
    params::{ComponentParam, ParamAttr, Params},
    tool::Tool,
    *,
};
include!(env!("WALK_LOCATIONS"));

fn put(v: &[u32]) {
    print!("{} ", v.len());
    for x in v {
        print!("{x} ");
    }
}
fn coords(s: Span) -> [u32; 5] {
    [s.line, s.col, s.end_col, s.source_id, 0]
}
fn emit(d: Store, root: u32, step: Option<Span>, expected: Vec<u32>) {
    put(&d.rows);
    put(&d
        .cells
        .iter()
        .map(|&x| u32::try_from(x).unwrap())
        .collect::<Vec<_>>());
    put(&d.ranges);
    put(&d.edges);
    print!("{root} ");
    put(&step.map(coords).unwrap_or_default()[..if step.is_some() { 5 } else { 0 }]);
    put(&expected);
    println!();
}
fn record<T: Wire + VisitSpans>(mut v: T, step: Option<Span>) {
    let mut store = Store::default();
    let root = v.pack(&mut store);
    let mut expected = vec![];
    v.visit_spans(&mut |s| {
        expected.extend(coords(*s));
        s.source_id = 100 + u32::try_from(expected.len()).unwrap();
    });
    emit(store, root, step, expected);
}
fn at(n: u32) -> Span {
    Span::at(n, n + 1, n + 3, n + 4)
}
pub(crate) fn main() {
    for file in ["case0", "case1"] {
        let f = parse(&std::fs::read_to_string(file).unwrap()).unwrap();
        record(f.components[0].clone(), None);
    }
    let mut comp = parse(&std::fs::read_to_string("case0").unwrap())
        .unwrap()
        .components
        .remove(0);
    for i in [3, 20, 100] {
        comp.requires.push(RequiresClause {
            expr: Expr::None(at(i)),
            span: at(i + 1),
        });
        comp.tasks.push(Task {
            name: "t".into(),
            kind: TaskKind::After,
            gate: None,
            key: Some(Expr::Hole(at(i + 2))),
            timer: (Expr::None(at(i + 3)), "a".into(), at(i + 4)),
            options: vec![("o".into(), Expr::None(at(i + 5)), at(i + 6))],
            span: at(i + 7),
        });
        comp.properties.push(PropertyDecl {
            kind: PropertyKind::Always,
            name: "q".into(),
            span: at(i + 8),
            lines: vec![PropertyLine {
                span: at(i + 9),
                form: PropertyForm::Expr(Expr::None(at(i + 10))),
            }],
        });
        comp.sequences.push(Sequence {
            name: "seq".into(),
            gate: None,
            key: None,
            tracks: Expr::Hole(at(i + 11)),
            options: vec![],
            ended: Some(("e".into(), at(i + 12))),
            span: at(i + 13),
        });
    }
    record(comp, None);
    let step = Step::Perf {
        steps: vec![
            Step::Reload { span: at(2) },
            Step::ExpectState {
                name: "x".into(),
                comparison: StateComparison::Equal,
                value: Expr::Typed(
                    Box::new(Expr::None(at(3))),
                    TypeExpr::Action(Some(vec![TypeExpr::Infer(at(4))]), at(5)),
                    at(6),
                ),
                span: at(7),
            },
        ],
        span: at(8),
    };
    record(step.clone(), Some(step.span()));
    let mut v = VNextSyntax::default();
    v.app = Some(AppDecl {
        root: "R".into(),
        capabilities: vec![
            AppCapability::Http("h".into(), at(2)),
            AppCapability::Routes(at(3)),
            AppCapability::Timers(at(4)),
            AppCapability::Storage(at(5)),
            AppCapability::Named("s".into(), at(6)),
        ],
        span: at(1),
    });
    v.prop_defaults
        .insert(("C".into(), "p".into()), Expr::None(at(7)));
    v.holes.push(at(8));
    v.source_shapes.insert("x".into(), TypeExpr::Infer(at(9)));
    record(v, None);
    let mut f = NameSpans::default();
    for i in [1, 2, 3] {
        f.extents.insert(at(i), at(i + 5));
        f.names.insert(at(i + 3), at(i + 6));
        f.margin_values.insert(at(i + 9), (at(i + 14), "v".into()));
    }
    let mut store = Store::default();
    let fields = [
        f.extents.pack(&mut store),
        f.names.pack(&mut store),
        f.sources.pack(&mut store),
        f.margin_values.pack(&mut store),
        NIL,
        NIL,
        NIL,
    ];
    let root = store.row(16, 0, &fields);
    let mut expected = vec![];
    f.visit_spans(&mut |s| expected.extend(coords(*s)));
    emit(store, root, None, expected);
}
