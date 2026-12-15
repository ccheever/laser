#![allow(unused_variables, dead_code)]
use ast::{BinOp, IdCarrier, OutcomeVariant, TypeExpr};
use contract_syntax::{Binds, Span, ast, parse};
include!(env!("WALK_LOANS"));

fn words(v: &[u32]) {
    print!("{} ", v.len());
    for x in v {
        print!("{x} ");
    }
}
fn head(p: &Shared) {
    words(&p.d.rows);
    words(
        &p.d.cells
            .iter()
            .map(|&v| u32::try_from(v).unwrap())
            .collect::<Vec<_>>(),
    );
    words(&p.d.ranges);
    words(&p.d.edges);
    words(&p.d.bytes.iter().copied().map(u32::from).collect::<Vec<_>>());
}
fn query(mode: u32, id: u32, rev: bool, answer: Vec<u32>) {
    print!("{mode} {id} {} ", rev as u32);
    words(&answer);
}
fn bound(b: Binds, dst: &mut Vec<u32>) {
    let names = b.iter().collect::<Vec<_>>();
    dst.extend([
        b.is_empty() as u32,
        b.contains("missing") as u32,
        u32::try_from(names.len()).unwrap(),
    ]);
    for s in names {
        assert!(b.contains(s));
        dst.push(u32::try_from(s.len()).unwrap());
        dst.extend(s.bytes().map(u32::from));
    }
}
fn id<T>(refs: &std::collections::BTreeMap<u32, &T>, needle: &T) -> u32 {
    *refs
        .iter()
        .find(|(_, v)| std::ptr::eq(**v, needle))
        .unwrap()
        .0
}
// One unused list and row first, so no projected tree uses ID 0 and an
// index scaled by a wrong factor reads a different entry.
fn pad(p: &mut Shared) {
    p.d.list(vec![]);
    p.d.row(0, 0, &[]);
}
fn view(ns: &[Node]) {
    let mut p = Shared::default();
    pad(&mut p);
    let root = p.deep_nodes(ns);
    head(&p);
    query(
        5,
        root,
        false,
        Node::walk(ns).map(|v| id(&p.nodes, v)).collect(),
    );
    for (&i, &n) in &p.nodes {
        for rev in [false, true] {
            let mut answer = vec![];
            let mut lists = n.scoped_child_lists();
            while let Some((list, b)) = if rev { lists.next_back() } else { lists.next() } {
                answer.push(u32::try_from(list.len()).unwrap());
                answer.extend(list.iter().map(|c| id(&p.nodes, c)));
                bound(b, &mut answer);
            }
            query(0, i, rev, answer);
            let mut copy = n.clone();
            let mut lists = copy.scoped_child_lists_mut();
            let mut answer = vec![];
            while let Some((list, b)) = if rev { lists.next_back() } else { lists.next() } {
                answer.push(u32::try_from(list.len()).unwrap());
                // The clone has distinct addresses. Compare children by their
                // position in the original direct list with equal contents.
                let original = n.child_lists().find(|x| *x == list).unwrap();
                answer.extend(original.iter().map(|c| id(&p.nodes, c)));
                bound(b, &mut answer);
            }
            query(1, i, rev, answer);
        }
        query(2, i, false, n.children().map(|c| id(&p.nodes, c)).collect());
        query(3, i, false, n.exprs().map(|e| id(&p.exprs, e)).collect());
    }
    println!();
}
fn expr(e: &Expr) {
    let mut p = Shared::default();
    pad(&mut p);
    let root = p.deep_expr(e);
    head(&p);
    query(6, root, false, e.walk().map(|v| id(&p.exprs, v)).collect());
    for (&i, &child) in &p.exprs {
        let mut answer = vec![];
        for (c, b) in child.scoped_operands() {
            answer.push(id(&p.exprs, c));
            bound(b, &mut answer);
        }
        query(4, i, false, answer);
    }
    println!();
}
pub(crate) fn main() {
    let file = parse(&std::fs::read_to_string("case0").unwrap()).unwrap();
    view(&file.components[0].view);
    let file = parse(&std::fs::read_to_string("case1").unwrap()).unwrap();
    expr(&file.components[0].derives[0].expr);
    let s = Span::point(1, 1);
    let a = || Box::new(Expr::Ident("a".into(), s));
    let attr = || Attr {
        name: "k".into(),
        value: *a(),
        span: s,
        written: true,
    };
    let pat = MatchPattern::Variant {
        qualifier: None,
        variant: "V".into(),
        bindings: vec!["x".into(), "π".into()],
    };
    let out = Some(Box::new(OutcomeSubject {
        name: "ok".into(),
        is_mutation: false,
        gate: Some(a()),
    }));
    view(&[]);
    view(&[
        Node::Children { span: s },
        Node::Empty(s),
        Node::Hole(s),
        Node::Slot {
            name: None,
            span: s,
        },
        Node::Let {
            name: "local".into(),
            value: *a(),
            body: vec![],
            span: s,
        },
        Node::WithStyle {
            attrs: vec![attr()],
            body: vec![Node::Hole(s)],
            span: s,
        },
        Node::Section {
            name: "S".into(),
            attrs: vec![attr()],
            when: Some(*a()),
            body: vec![Node::Empty(s)],
            span: s,
        },
        Node::Section {
            name: "T".into(),
            attrs: vec![attr()],
            when: None,
            body: vec![],
            span: s,
        },
        Node::MatchArms {
            tag: 0,
            subject: *a(),
            outcome: out.clone(),
            arms: vec![
                ViewMatchArm {
                    pattern: pat.clone(),
                    body: vec![Node::Children { span: s }],
                    span: s,
                },
                ViewMatchArm {
                    pattern: MatchPattern::Wildcard,
                    body: vec![Node::Empty(s)],
                    span: s,
                },
                ViewMatchArm {
                    pattern: MatchPattern::StrLits(vec!["k".into()]),
                    body: vec![],
                    span: s,
                },
            ],
            span: s,
        },
        Node::Element {
            tag: "e".into(),
            positional: vec![*a(), *a()],
            attrs: vec![attr(), attr()],
            children: vec![],
            span: s,
            instance: 0,
        },
        Node::Use {
            name: "E".into(),
            args: vec![attr()],
            children: vec![],
            span: s,
        },
        Node::Each {
            tag: 0,
            var: "i".into(),
            index: None,
            list: *a(),
            key: *a(),
            body: vec![],
            span: s,
        },
    ]);
    expr(&Expr::List(
        vec![
            Expr::Str("str".into(), s),
            Expr::Bool(false, s),
            Expr::None(s),
            Expr::Hole(s),
            Expr::Some(a(), s),
            Expr::Template(
                vec![
                    TemplatePart::Text("x".into()),
                    TemplatePart::Expr(*a()),
                    TemplatePart::Text("z".into()),
                ],
                s,
            ),
            Expr::RecordUpdate {
                base: a(),
                fields: vec![*a(), *a()],
                span: s,
            },
            Expr::NamedArg("n".into(), a(), s),
            Expr::Ternary(a(), a(), a(), s),
            Expr::ParseId {
                entity: "N".into(),
                carrier: IdCarrier::String,
                expr: a(),
                span: s,
            },
            Expr::EnumVariant {
                enum_name: "E".into(),
                variant: "V".into(),
                args: vec![*a()],
                span: s,
            },
            Expr::OutcomeIs {
                subject: a(),
                variant: OutcomeVariant::Ok,
                span: s,
            },
            Expr::Let {
                name: "v".into(),
                value: a(),
                body: a(),
                span: s,
            },
            Expr::Typed(a(), TypeExpr::Infer(s), s),
        ],
        s,
    ));
    for outcome in [
        None,
        out.clone(),
        out.map(|mut o| {
            o.gate = None;
            o
        }),
    ] {
        expr(&Expr::EnumMatch {
            subject: a(),
            outcome,
            arms: vec![
                EnumMatchArm {
                    pattern: pat.clone(),
                    body: *a(),
                    span: s,
                },
                EnumMatchArm {
                    pattern: MatchPattern::Wildcard,
                    body: *a(),
                    span: s,
                },
            ],
            span: s,
        });
    }
    let mut seed = 0x5eed_u32;
    for _ in 0..5 {
        let mut e = a();
        for _ in 0..9 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            e = Box::new(match seed % 4 {
                0 => Expr::Binary(BinOp::Sub, e, a(), s),
                1 => Expr::Some(e, s),
                2 => Expr::Arrow {
                    params: vec![],
                    body: e,
                    span: s,
                },
                _ => Expr::Let {
                    name: "λ".into(),
                    value: a(),
                    body: e,
                    span: s,
                },
            });
        }
        expr(&e);
    }
}
