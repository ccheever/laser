use super::{ck_input::tag, record};
use crate::{checks::*, ComponentTypes, Scope, Sink, Ty, Types};
use contract_syntax::{Attr, Binding, Expr, Node, Owner, Span};
#[path = "view_input.rs"]
mod view;

fn site(i: u32) -> Span {
    Span::at(i, 1, i, i + 2)
}
fn id(s: &str, i: u32) -> Expr {
    Expr::Ident(s.into(), site(i))
}
fn num(i: u32) -> Expr {
    Expr::Number(4., site(i))
}
fn flag(i: u32) -> Expr {
    Expr::Bool(true, site(i))
}
fn elt(name: &str, positional: Vec<Expr>, attrs: Vec<Attr>) -> Node {
    Node::Element {
        tag: name.into(),
        positional,
        attrs,
        children: vec![],
        instance: 0,
        span: site(1),
    }
}
fn when(tag: u32, cond: Expr, then: Vec<Node>, otherwise: Vec<Node>) -> Node {
    Node::When {
        tag,
        cond,
        then,
        otherwise,
        span: site(tag),
    }
}
fn attr(name: &str, value: Expr, i: u32) -> Attr {
    Attr {
        name: name.into(),
        value,
        span: site(i),
        written: true,
    }
}
fn each(list: Expr, body: Vec<Node>) -> Node {
    Node::Each {
        tag: 6,
        list,
        var: "row".into(),
        index: Some("idx".into()),
        key: id("idx", 7),
        body,
        span: site(5),
    }
}
fn root() -> contract_syntax::Component {
    contract_syntax::parse("component Main\n  view\n    text \"ok\"\n")
        .unwrap()
        .components
        .remove(0)
}
fn binding(name: &str, expr: Expr, i: u32) -> Binding {
    Binding {
        name: name.into(),
        expr,
        span: site(i),
    }
}

pub fn run() {
    let types = Types::default();
    let scope = Scope::default();
    for cond in [
        flag(2),
        num(2),
        Expr::Str("true".into(), site(2)),
        Expr::None(site(2)),
    ] {
        let t = crate::infer(&cond, &scope, &types.shapes).unwrap();
        let mut sink = Sink::default();
        check_view(
            &[when(1, cond, vec![], vec![])],
            &scope,
            &types.shapes,
            &mut sink,
        );
        let msg = match &sink.errors[..] {
            [] => "",
            [e] => {
                assert_eq!((e.id, e.span), ("type-condition", site(2)));
                &e.message
            }
            _ => unreachable!(),
        };
        record(
            "visit",
            &[4, tag(&t)],
            "",
            "",
            "",
            "",
            sink.errors.len() as u32,
            msg.as_bytes(),
        );
    }
    for name in ["input", "scroll", "text", "switch", ""] {
        for words in [
            &[][..],
            &["document"],
            &["multiple", "switch", "document", "other"],
            &["switch", "multiple", "switch"],
        ] {
            let nodes = [elt(
                name,
                words
                    .iter()
                    .enumerate()
                    .map(|(j, w)| id(w, j as u32 + 2))
                    .collect(),
                vec![],
            )];
            let mut sink = Sink::default();
            check_view(&nodes, &scope, &types.shapes, &mut sink);
            let mut actions = vec![b':'];
            for i in 0..words.len() {
                actions.push(
                    if sink.errors.iter().any(|e| e.span == site(i as u32 + 2)) {
                        b'p'
                    } else {
                        b'-'
                    },
                )
            }
            actions.push(b'c');
            let (p, a) = view::rows(&nodes, false);
            record("visit", &p, &a, "", "", "", 0, &actions);
        }
    }
    let mut c = root();
    c.view = vec![when(5, flag(1), vec![], vec![])];
    let mut ct = ComponentTypes::default();
    let root = Owner::Root;
    let instance = Owner::Instance;
    let arm = Owner::Arm { tag: 5, arm: 0 };
    let missed = Owner::Arm { tag: 37, arm: 1 };
    for owners in [
        vec![],
        vec![root],
        vec![instance],
        vec![arm],
        vec![root, instance, arm],
        vec![instance, root],
        vec![arm, root, instance],
    ] {
        let mut p = vec![0];
        p.extend(owners.iter().map(|o| match o {
            Owner::Root => 0,
            Owner::Instance => 1,
            Owner::Arm { .. } => 2,
        }));
        let scopes = owned_scopes(&c, &ct, &types, &owners);
        record(
            "owners",
            &p,
            "",
            "",
            "",
            "",
            (!scopes.is_empty()) as u32,
            &[],
        );
        c.states = owners
            .iter()
            .enumerate()
            .map(|(i, _)| binding(&format!("x{i}"), num(3), i as u32 + 9))
            .collect();
        ct.slots = vec![Ty::Unknown; owners.len()];
        infer_owned_state_initializers(&c, &mut ct, &types, Some(&owners)).unwrap();
        p[0] = 1;
        record(
            "owners",
            &p,
            "",
            "",
            "",
            "",
            ct.slots.contains(&Ty::Number) as u32,
            &[],
        );
        c.states.clear();
        ct.slots.clear();
    }
    for name in ["a", "state#8", "雪", ""] {
        c.states = vec![binding(name, num(3), 4)];
        ct.slots = vec![Ty::Unknown];
        let e = infer_owned_state_initializers(&c, &mut ct, &types, Some(&[missed])).unwrap_err();
        assert_eq!((e.id, e.span), ("type-row-slot", site(4)));
        record("owners", &[3], name, "", "", "", 1, e.message.as_bytes());
    }
}

// Hold the Rust and adapted APIs to identical final slots, ordered
// diagnostics, arm bindings and region depths in addition to raw vectors.
pub fn application() {
    let types = Types::default();
    let mut c = root();
    let zone = || when(8, flag(9), vec![], vec![]);
    let list = || Expr::List(vec![num(17)], site(18));
    let missing = || {
        elt(
            "text",
            vec![id("missing", 32)],
            vec![attr("class", num(33), 34)],
        )
    };
    let mut views = vec![
        vec![],
        vec![each(list(), vec![zone()])],
        vec![each(num(19), vec![zone()])],
        vec![when(
            5,
            num(20),
            vec![missing()],
            vec![each(list(), vec![zone()])],
        )],
        vec![Node::Use {
            name: "Child".into(),
            args: vec![attr("foo", id("extra", 45), 46)],
            children: vec![missing(), zone()],
            span: site(47),
        }],
        vec![Node::WithStyle {
            attrs: vec![],
            body: vec![missing(), zone()],
            span: site(48),
        }],
    ];
    for subject in [
        num(30),
        Expr::Some(Box::new(num(21)), site(22)),
        id("noSubject", 40),
    ] {
        views.push(vec![Node::Match {
            tag: 7,
            subject: subject.clone(),
            some: ("x".into(), vec![missing(), zone()]),
            none: vec![elt("text", vec![id("other", 60)], vec![])],
            span: site(23),
        }]);
        views.push(vec![Node::Let {
            name: "z".into(),
            value: subject,
            body: vec![zone(), missing()],
            span: site(24),
        }]);
    }
    let mut count = 0;
    for view in views {
        c.view = view;
        let mut sink = Sink::default();
        check_view(&c.view, &Scope::default(), &types.shapes, &mut sink);
        println!("view {:?}", sink.errors);
        for tag in [5, 6, 7, 8, 99] {
            for var in ["row", "idx", "x", "z", "a", "bad"] {
                c.states = vec![
                    binding("a", num(1), 2),
                    binding("b", id(var, 3), 4),
                    binding("c", id("b", 10), 11),
                    binding("d", num(12), 13),
                ];
                let mut ct = ComponentTypes::default();
                ct.slots = vec![Ty::Unknown; 4];
                let owners = [
                    Owner::Instance,
                    Owner::Arm { tag, arm: 0 },
                    Owner::Instance,
                    Owner::Instance,
                ];
                let scopes = owned_scopes(&c, &ct, &types, &owners);
                let environment: Vec<_> = scopes
                    .iter()
                    .map(|(key, s)| (key, s.region_depth(), s.lookup(var)))
                    .collect();
                let res = infer_owned_state_initializers(&c, &mut ct, &types, Some(&owners));
                println!("state {environment:?} {res:?} {:?}", ct.slots);
                count += 1;
            }
        }
    }
    assert_eq!(count, 360);
}
