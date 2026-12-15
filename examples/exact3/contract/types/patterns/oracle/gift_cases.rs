use super::*;
use crate::{injects, ComponentTypes, Ref, Scope, Types};
use contract_syntax::ast::vnext::MatchPattern;
use contract_syntax::{Binding, File, Node, Param, ViewMatchArm};
use std::collections::BTreeSet;
#[cfg(record_vectors)]
pub(crate) mod log {
    use super::*;
    use std::{cell::RefCell, collections::HashMap};
    #[derive(Default)]
    struct Events {
        idx: HashMap<usize, usize>,
        steps: Vec<u32>,
        count: usize,
        node: usize,
    }
    thread_local! {static E:RefCell<Events>=RefCell::default();}
    pub fn id<T>(v: &T) -> usize {
        E.with(|e| e.borrow().idx[&(v as *const T as usize)])
    }
    fn put<T>(v: &T, i: usize) {
        E.with(|e| e.borrow_mut().idx.insert(v as *const T as usize, i));
    }
    pub fn begin(g: &input::Graph, file: &File, root: &Scope) {
        E.with(|e| {
            *e.borrow_mut() = Events {
                count: file.components.len(),
                ..Events::default()
            }
        });
        put(root, 0);
        for (i, b) in g.bindings.iter().enumerate() {
            put(*b, i)
        }
        for (i, n) in g.nodes.iter().enumerate() {
            put(*n, i)
        }
        for (i, &(ci, j)) in g.wants.iter().enumerate() {
            let c = &file.components[ci];
            put(&c.injects[j - c.props.len()], i)
        }
    }
    pub fn step(op: u32, key: usize, arg: usize) {
        E.with(|e| e.borrow_mut().steps.extend([op, key as u32, arg as u32]))
    }
    pub fn last() -> (usize, usize) {
        E.with(|e| {
            let e = e.borrow();
            let n = e.steps.len();
            (e.steps[n - 2] as usize, e.steps[n - 1] as usize)
        })
    }
    pub fn loan() -> usize {
        E.with(|e| {
            let e = e.borrow();
            e.count + e.steps.len() / 3
        })
    }
    pub fn scope(sc: &Scope, i: usize) {
        put(sc, i)
    }
    pub fn local(sc: &Scope) {
        put(sc, loan())
    }
    pub fn provide(b: &Binding, sc: &Scope) {
        step(1, id(b), id(sc))
    }
    pub fn inject(op: u32, b: &Binding, param: &Param) {
        step(op, id(b), id(param))
    }
    pub fn node(node: &Node, sc: &Scope) {
        let i = id(node);
        E.with(|e| e.borrow_mut().node = i);
        let op = match node {
            Node::Each { .. } => 5,
            Node::Match { .. } => 6,
            Node::MatchArms { .. } => 8,
            Node::Let { .. } => 10,
            _ => return,
        };
        step(op, i, id(sc))
    }
    pub fn stop(op: u32) {
        let i = E.with(|e| e.borrow().node);
        step(op, i, 0)
    }
    pub fn end() -> Vec<u8> {
        E.with(|e| {
            e.borrow()
                .steps
                .iter()
                .flat_map(|n| n.to_le_bytes())
                .collect()
        })
    }
}
fn ask(name: &str, children: Vec<Node>) -> Node {
    Node::Use {
        name: name.into(),
        args: vec![],
        children,
        span: site(3),
    }
}
fn give(name: &str, e: Expr, at: u32) -> Binding {
    Binding {
        name: name.into(),
        expr: e,
        span: site(at),
    }
}
fn val(name: &str) -> Expr {
    Expr::Ident(name.into(), site(11))
}
fn child() -> Node {
    Node::Children { span: site(4) }
}
fn given() -> Vec<Binding> {
    vec![give("x", Expr::Bool(true, site(9)), 9)]
}
fn exercise(
    nodes: &[Node],
    provides: &[Binding],
    file: &File,
    types: &Types,
    closed: &BTreeSet<String>,
) -> Option<TypeError> {
    let mut sc = Scope::default();
    sc.push(vec![
        ("list".into(), Ref::Param(0), Ty::List(Box::new(Ty::Bool))),
        (
            "opt".into(),
            Ref::Param(1),
            Ty::Option(Box::new(Ty::String)),
        ),
        ("s".into(), Ref::Param(2), Ty::String),
        ("cmd".into(), Ref::Action(0), Ty::Action(None)),
        ("n".into(), Ref::Param(4), Ty::Number),
    ]);
    #[cfg(record_vectors)]
    let graph = input::graph(nodes, provides, types, file, closed);
    #[cfg(record_vectors)]
    log::begin(&graph, file, &sc);
    let err = injects::check_injects(nodes, provides, &sc, types, file, closed).err();
    #[cfg(not(record_vectors))]
    println!("injection {:?}", err);
    #[cfg(record_vectors)]
    if err.as_ref().map_or(true, |e| e.id == "syntax-inline-depth") && graph.x.p.len() <= 768 {
        let plan = log::end();
        assert!(plan.len() <= 1024);
        record("inject", &graph.x.p, &graph.x.a, "", "", "", 0, &plan)
    }
    err
}
fn nested(name: &str, e: Expr, body: Vec<Node>) -> Node {
    Node::Let {
        name: name.into(),
        value: e,
        body,
        span: site(13),
    }
}
fn each(list: Expr, body: Vec<Node>) -> Node {
    Node::Each {
        var: "row".into(),
        index: Some("idx".into()),
        list,
        key: Expr::None(site(10)),
        body,
        span: site(21),
        tag: 3,
    }
}
fn option(subject: Expr, some: Vec<Node>, none: Vec<Node>) -> Node {
    Node::Match {
        subject,
        some: ("inner".into(), some),
        none,
        span: site(23),
        tag: 7,
    }
}
fn arms(subject: Expr) -> Node {
    Node::MatchArms {
        subject,
        outcome: None,
        tag: 8,
        span: site(18),
        arms: vec![
            ViewMatchArm {
                pattern: MatchPattern::StrLits(vec!["one".into()]),
                body: vec![nested("l", val("s"), vec![])],
                span: site(12),
            },
            ViewMatchArm {
                pattern: MatchPattern::Wildcard,
                body: vec![ask("Consumer", vec![])],
                span: site(15),
            },
        ],
    }
}
fn example() -> (File, Types) {
    let mut f = contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap();
    let base = f.components[0].clone();
    let mut ts = Types::default();
    ts.components.push(ComponentTypes::default());
    for name in [
        "Consumer",
        "Container",
        "Slot",
        "Closed",
        "Cycle",
        "Act",
        "Twice",
        "Consumer",
    ] {
        let mut c = base.clone();
        c.name = name.into();
        c.view.clear();
        let mut ct = ComponentTypes::default();
        match name {
            "Consumer" if f.components.len() > 2 => c.view = vec![ask("Cycle", vec![])],
            "Consumer" | "Act" => {
                let action = name == "Act";
                for (key, t) in [
                    ("absent", Ty::Number),
                    ("x", if action { Ty::Action(None) } else { Ty::Bool }),
                ] {
                    c.injects.push(Param {
                        name: key.into(),
                        ty: None,
                        span: site(2),
                    });
                    ct.props.push(t)
                }
                c.view = vec![nested("a", val("x"), vec![])];
            }
            "Container" => {
                c.provides = vec![give("x", Expr::Bool(false, site(22)), 22)];
                c.view = vec![ask("Consumer", vec![]), ask("Consumer", vec![])]
            }
            "Slot" => {
                c.slot = true;
                c.view = vec![child(), child()];
                c.provides = vec![give("x", Expr::Str("s".into(), site(12)), 12)]
            }
            "Cycle" | "Closed" => c.view = vec![ask("Cycle", vec![])],
            "Twice" => {
                c.slot = true;
                c.view = vec![ask("Slot", vec![child()])]
            }
            _ => unreachable!(),
        }
        ts.components.push(ct);
        f.components.push(c)
    }
    (f, ts)
}
pub fn run() {
    let (f, t) = example();
    let closed = ["Closed".into()].into();
    let use_x = || ask("Consumer", vec![]);
    let extra = || nested("z", val("missing"), vec![use_x()]);
    let next = |body| Node::WithStyle {
        body,
        attrs: vec![],
        span: site(31),
    };
    let gift = given();
    for v in [
        vec![],
        vec![use_x()],
        vec![child(), ask("Unknown", vec![ask("Cycle", vec![])])],
        vec![use_x(), use_x(), next(vec![use_x()]), use_x()],
        vec![ask("Container", vec![]), use_x(), ask("Container", vec![])],
        vec![ask("Slot", vec![use_x()]), ask("Slot", vec![extra()])],
        vec![nested(
            "v",
            val("list"),
            vec![ask("Slot", vec![each(val("v"), vec![])])],
        )],
        vec![use_x(), ask("Closed", vec![use_x(), use_x()])],
        vec![ask("Twice", vec![extra(), use_x()])],
        vec![ask("Closed", vec![extra()])],
        vec![ask("Closed", vec![])],
        vec![ask("Cycle", vec![])],
        vec![Node::When {
            tag: 0,
            cond: val("g"),
            then: vec![ask("Container", vec![])],
            otherwise: vec![extra()],
            span: site(21),
        }],
        vec![Node::Section {
            attrs: vec![],
            body: vec![use_x()],
            when: None,
            name: "one".into(),
            span: site(20),
        }],
        vec![
            Node::Empty(site(1)),
            Node::Hole(site(10)),
            Node::Slot {
                name: None,
                span: site(4),
            },
            extra(),
        ],
        vec![nested(
            "v",
            val("list"),
            vec![each(val("v"), vec![nested("r", val("row"), vec![use_x()])])],
        )],
        vec![option(val("opt"), vec![arms(val("inner"))], vec![extra()])],
        vec![option(val("opt"), vec![], vec![])],
        vec![arms(val("s"))],
        vec![ask(
            "Slot",
            vec![each(val("list"), vec![nested("i", val("idx"), vec![])])],
        )],
        vec![ask("Container", vec![ask("Cycle", vec![])]), use_x()],
    ] {
        for providers in [&[][..], &gift[..]] {
            exercise(&v, providers, &f, &t, &closed);
        }
    }
    let mut alternate = f.clone();
    alternate.components[5].view = vec![ask("Closed", vec![])];
    exercise(
        &[ask("Cycle", vec![])],
        &[],
        &alternate,
        &t,
        &BTreeSet::new(),
    );
    let mut pass = f.clone();
    pass.components[2].provides[0].name = "inner".into();
    exercise(&[ask("Container", vec![])], &gift, &pass, &t, &closed);
    let bad = give("x", val("n"), 5);
    let success = exercise(&[use_x()], &[bad.clone(), gift[0].clone()], &f, &t, &closed);
    assert!(success.is_none());
    let err = exercise(&[use_x()], &[gift[0].clone(), bad.clone()], &f, &t, &closed).unwrap();
    record(
        "supply",
        &[3, 0],
        "x",
        "number",
        "Consumer",
        "bool",
        1,
        err.message.as_bytes(),
    );
    record("supply", &[3, 1], "x", "bool", "Consumer", "bool", 0, &[]);
    exercise(&[use_x()], &[give("x", val("unknown"), 1)], &f, &t, &closed);
    exercise(
        &[ask("Act", vec![])],
        &[give("x", val("cmd"), 6)],
        &f,
        &t,
        &closed,
    );
    exercise(&[ask("Act", vec![])], &gift, &f, &t, &closed);
    exercise(&[ask("Slot", vec![use_x()])], &[bad], &f, &t, &closed);
    let error = exercise(&[ask("Cycle", vec![])], &[], &f, &t, &closed).unwrap();
    record(
        "supply",
        &[11],
        "Cycle",
        "",
        "",
        "",
        4,
        error.message.as_bytes(),
    );
    for mode in [5, 6] {
        for (v, t0) in [
            ("list", Ty::List(Box::new(Ty::Bool))),
            ("opt", Ty::Option(Box::new(Ty::String))),
            ("s", Ty::String),
            ("n", Ty::Number),
        ] {
            let node = if mode == 5 {
                each(val(v), vec![])
            } else {
                option(val(v), vec![], vec![])
            };
            let err = exercise(&[node], &[], &f, &t, &closed);
            record(
                "supply",
                &[mode, input::tag(&t0)],
                "",
                &t0.to_string(),
                "",
                "",
                if err.is_none() { 0 } else { mode - 3 },
                err.as_ref().map_or(&[], |e| e.message.as_bytes()),
            );
        }
    }
    let mut root = f.clone();
    root.components.truncate(1);
    exercise(&[each(val("s"), vec![])], &[], &root, &t, &closed);
    exercise(&[each(val("s"), vec![])], &gift, &root, &t, &closed);
    let mut chain = Node::Empty(site(10));
    for _ in 0..255 {
        chain = next(vec![chain])
    }
    assert!(exercise(std::slice::from_ref(&chain), &[], &f, &t, &closed).is_none());
    let e = exercise(&[next(vec![chain])], &[], &f, &t, &closed).unwrap();
    record("supply", &[12], "", "", "", "", 4, e.message.as_bytes());
}
