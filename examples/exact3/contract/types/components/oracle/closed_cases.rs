use super::*;
use crate::{closed, ComponentTypes, Types};
use contract_syntax::{
    Action, Attr, Binding, Component, File, Node, Param, Persist, PropertyDecl, PropertyKind,
    RequiresClause, Stmt, TypeExpr,
};

fn literal() -> Expr {
    Expr::Bool(true, site(1))
}
fn var(name: &str) -> Expr {
    Expr::Ident(name.into(), site(2))
}
fn attr(name: &str, value: Expr) -> Attr {
    Attr {
        name: name.into(),
        value,
        span: site(4),
        written: true,
    }
}
fn element(name: &str, children: Vec<Node>) -> Node {
    Node::Element {
        tag: name.into(),
        positional: vec![],
        attrs: vec![],
        children,
        instance: 0,
        span: site(1),
    }
}
fn call(name: &str) -> Node {
    Node::Use {
        name: name.into(),
        children: vec![],
        args: vec![],
        span: site(2),
    }
}
fn decl(name: &str) -> Binding {
    Binding {
        name: name.into(),
        expr: literal(),
        span: site(5),
    }
}
fn param(name: &str) -> Param {
    Param {
        name: name.into(),
        ty: Some(TypeExpr::Named("bool".into(), site(2))),
        span: site(3),
    }
}
fn example(count: usize) -> (File, Types) {
    let mut f = contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap();
    let mut c = f.components[0].clone();
    c.name = "Child".into();
    c.view = vec![element("text", vec![])];
    f.components[0].view = vec![element("column", vec![call("Child"); count])];
    f.components.push(c);
    let mut t = Types::default();
    t.components.resize_with(2, ComponentTypes::default);
    (f, t)
}
#[cfg(record_vectors)]
thread_local! {static REQUESTS:std::cell::RefCell<Vec<usize>>=Default::default();}
#[cfg(record_vectors)]
pub(crate) fn request(i: usize) {
    REQUESTS.with(|v| v.borrow_mut().push(i))
}
#[cfg(record_vectors)]
fn check_attr(a: &Attr) -> bool {
    let data = input::attr(a);
    let v = closed::closed_attr_ok(a);
    record("attr", &data.p, &data.a, &a.name, "", "", v as u32, &[]);
    v
}
fn test(f: &File, t: &Types) {
    let result = closed::select_unexpanded(f, t);
    #[cfg(not(record_vectors))]
    println!("keep {result:?}");
    #[cfg(record_vectors)]
    {
        let mut x = input::graph(f, t);
        let req = REQUESTS.with(|v| std::mem::take(&mut *v.borrow_mut()));
        let bytes = |xs: &[usize]| {
            xs.iter()
                .flat_map(|&i| (i as u32).to_le_bytes())
                .collect::<Vec<u8>>()
        };
        assert!(x.p.len() <= 768, "{} words", x.p.len());
        record("closed", &x.p, &x.a, "", "", "", 0, &bytes(&req));
        for i in req {
            let c = &f.components[i];
            let ct = &t.components[i];
            let data = input::candidate(f, c, ct, check_attr);
            let ok = closed::is_closed_candidate(f, c, ct);
            assert!(data.p.len() <= 768);
            record("candidate", &data.p, &data.a, "", "", "", ok as u32, &[]);
            x.p[10 + 11 * i + 4] = ok as u32;
        }
        x.p[8] = 1;
        let mut indices = result
            .iter()
            .map(|key| f.components.iter().rposition(|c| &c.name == key).unwrap())
            .collect::<Vec<_>>();
        indices.sort();
        record("closed", &x.p, &x.a, "", "", "", 0, &bytes(&indices))
    }
}
fn attributes() {
    for key in [
        "-exact-menu-keys",
        "-exact-menu-remove",
        "a11y-merge",
        "action",
        "class",
        "contextTarget",
        "delete",
        "historyswipe",
        "listStyle",
        "navigate",
        "popover",
        "role",
        "surface",
        "swipeLeading",
        "swipeTrailing",
        "wrap-flow",
        "navigation",
        "navigationFoo",
        "anavigation",
        "aria-",
        "aria-label",
        "aria",
        ":hover",
        "x:y",
        "x:",
        "resize",
        "capture",
        "press",
        "href",
        "alt",
        "id",
        "testId",
        "style",
        "class ",
        "☃",
        "",
    ] {
        for expr in [
            literal(),
            Expr::None(site(3)),
            Expr::Str("x".into(), site(2)),
            Expr::Number(2.0, site(2)),
            var("x"),
            Expr::Some(Box::new(var("x")), site(5)),
            Expr::Some(Box::new(var("@exact_rm")), site(5)),
        ] {
            let (mut f, t) = example(8);
            let Node::Element { attrs, .. } = &mut f.components[1].view[0] else {
                unreachable!()
            };
            attrs.push(attr(key, expr));
            test(&f, &t);
        }
    }
}
fn shapes() {
    for tag in [
        "view", "column", "row", "text", "image", "hr", "progress", "button", "link", "div",
        "scroll", "☃", "button ",
    ] {
        for mode in 0..14 {
            let (mut f, t) = example(8);
            let mut element0 = element(tag, vec![]);
            let Node::Element {
                attrs,
                children,
                positional,
                ..
            } = &mut element0
            else {
                unreachable!()
            };
            if mode & 1 != 0 {
                attrs.push(attr("appearance", Expr::Str("none".into(), site(4))))
            }
            match mode / 2 {
                1 => children.push(element("row", vec![element("text", vec![])])),
                2 => positional.push(literal()),
                3 => positional.push(Expr::Some(Box::new(var("a")), site(3))),
                4 => attrs.push(attr("appearance", Expr::Str("native".into(), site(4)))),
                5 => children.push(element("row", vec![])),
                6 => {
                    attrs.push(attr("appearance", Expr::Str("native".into(), site(4))));
                    positional.push(literal())
                }
                _ => {}
            }
            f.components[1].view = vec![element0.clone()];
            test(&f, &t);
            f.components[1].view = vec![element("column", vec![element0])];
            test(&f, &t)
        }
    }
    for n in [
        Node::Children { span: site(2) },
        Node::WithStyle {
            attrs: vec![],
            body: vec![],
            span: site(1),
        },
        Node::MatchArms {
            tag: 0,
            subject: var("x"),
            outcome: None,
            arms: vec![],
            span: site(1),
        },
        Node::Empty(site(2)),
        Node::Section {
            name: "a".into(),
            attrs: vec![],
            when: None,
            body: vec![],
            span: site(1),
        },
        Node::Slot {
            name: None,
            span: site(1),
        },
        Node::Hole(site(3)),
        Node::When {
            tag: 1,
            cond: literal(),
            then: vec![],
            otherwise: vec![],
            span: site(1),
        },
        Node::Let {
            name: "v".into(),
            value: literal(),
            body: vec![],
            span: site(1),
        },
    ] {
        let (mut f, t) = example(8);
        f.components[1].view = vec![element("row", vec![n.clone()])];
        test(&f, &t);
        f.components[1].view = vec![n];
        test(&f, &t)
    }
}
fn local() {
    for mode in 0..23 {
        let (mut f, mut t) = example(8);
        let c = &mut f.components[1];
        let ct = &mut t.components[1];
        match mode {
            0 => c.provides.push(decl("s")),
            1 => c.injects.push(param("a")),
            2 => c.requires.push(RequiresClause {
                expr: literal(),
                span: site(2),
            }),
            3 => c.properties.push(PropertyDecl {
                name: "p".into(),
                kind: PropertyKind::Always,
                span: site(1),
                lines: vec![],
            }),
            4 | 5 | 6 => {
                c.states.push(decl("s"));
                c.persist.push(Persist {
                    name: if mode == 4 { "s" } else { "other" }.into(),
                    span: site(2),
                });
                ct.slots
                    .push(if mode == 6 { Ty::Unknown } else { Ty::Bool })
            }
            7 => ct.derives.push(Ty::Unknown),
            8 => ct.actions.push(vec![Ty::Unknown]),
            9 => ct.props.push(Ty::Action(None)),
            10 => ct.props.push(Ty::Action(Some(vec![Ty::Unknown]))),
            11 => ct.props.push(Ty::Action(Some(vec![Ty::String]))),
            12 => c.view.clear(),
            13 => c.view.push(element("row", vec![])),
            _ => {
                c.states.push(decl("s"));
                ct.slots.push(Ty::Bool);
                c.props.push(param("x"));
                ct.props.push(if mode == 19 {
                    Ty::Action(Some(vec![]))
                } else {
                    Ty::String
                });
                let mut a = Action {
                    name: "act".into(),
                    params: vec![param("v")],
                    body: vec![],
                    requires: vec![],
                    span: site(4),
                };
                let x = if mode == 18 || mode == 19 {
                    literal()
                } else {
                    var("x")
                };
                let mut target = "s";
                if mode == 15 {
                    target = "other"
                }
                a.body.push(Stmt::Assign {
                    target: target.into(),
                    expr: x,
                    span: site(4),
                });
                if mode == 16 {
                    a.body.push(Stmt::Command {
                        name: "copy".into(),
                        args: vec![],
                        span: site(4),
                    })
                }
                if mode == 17 {
                    a.params[0].ty = None
                }
                if mode == 20 {
                    a.body = vec![Stmt::Let {
                        name: "x".into(),
                        expr: Expr::Call("x".into(), vec![], site(2)),
                        span: site(4),
                    }]
                }
                if mode == 21 {
                    a.body = vec![Stmt::If {
                        cond: var("x"),
                        then: vec![],
                        otherwise: vec![],
                        span: site(1),
                    }]
                }
                c.actions.push(a);
                ct.actions.push(vec![Ty::Bool]);
                let Node::Element { children, .. } = &mut f.components[0].view[0] else {
                    unreachable!()
                };
                for n in children {
                    let Node::Use { args, .. } = n else {
                        unreachable!()
                    };
                    args.push(attr("x", literal()))
                }
            }
        }
        test(&f, &t)
    }
}
fn yields() -> Node {
    Node::Children { span: site(3) }
}
fn dag() {
    for depth in [1, 2, 4, 15, 16, 17, 18] {
        for mode in 0..6 {
            let (mut f, mut t) = example(1);
            let mut last = "Child".to_string();
            for i in 0..depth {
                let mut c = f.components[1].clone();
                c.name = last.clone();
                c.slot = true;
                let next = if mode == 1 {
                    format!("C{}", 100 - i)
                } else {
                    format!("C{i}")
                };
                let node = if i + 1 < depth {
                    call(&next)
                } else {
                    match mode {
                        2 => call("Child"),
                        3 => call(&last),
                        4 => call("unknown"),
                        _ => element("text", vec![]),
                    }
                };
                let mut kids = vec![node];
                if i == 0 {
                    kids.extend([yields(), yields()])
                }
                c.view = vec![element("row", kids)];
                if i == 0 {
                    f.components[1] = c
                } else {
                    f.components.push(c);
                    t.components.push(ComponentTypes::default())
                }
                last = next
            }
            if mode == 5 {
                f.components[1..].reverse()
            }
            test(&f, &t)
        }
    }
    for n in [0, 1, 2, 7, 8, 9] {
        let (mut f, t) = example(n);
        test(&f, &t);
        for m in 0..3 {
            let Node::Element { children, .. } = &mut f.components[1].view[0] else {
                unreachable!()
            };
            *children = vec![yields(); m];
            test(&f, &t)
        }
    }
}
fn sites() {
    for tag in [
        "view", "column", "row", "button", "canvas", "dialog", "dl", "g", "list", "ol", "option",
        "p", "select", "svg", "table", "text", "time", "tr", "ul", "unknown",
    ] {
        for nested in [false, true] {
            let (mut f, t) = example(8);
            let root = f.components[0].view.remove(0);
            let Node::Element { children, .. } = root else {
                unreachable!()
            };
            f.components[0].view = vec![element(
                tag,
                if nested {
                    vec![element("column", children)]
                } else {
                    children
                },
            )];
            test(&f, &t)
        }
    }
    for mode in 0..21 {
        let (mut f, mut t) = example(8);
        let mut other = f.components[1].clone();
        other.name = "Other".into();
        let mut root = f.components[0].view.remove(0);
        let Node::Element {
            children, attrs, ..
        } = &mut root
        else {
            unreachable!()
        };
        match mode {
            0 => {
                t.shapes.route_components.insert("Child".into());
            }
            1 => f.components[1].props.push(param("x")),
            2 => {
                t.components.pop();
            }
            3..=6 => attrs.push(attr(
                ["contextTarget", "role", "a11y-merge", "popover"][mode - 3],
                literal(),
            )),
            7 => {
                root = Node::WithStyle {
                    attrs: vec![],
                    body: vec![root],
                    span: site(1),
                }
            }
            8 => {
                root = Node::When {
                    tag: 0,
                    cond: literal(),
                    then: vec![root],
                    otherwise: vec![],
                    span: site(2),
                }
            }
            9 => {
                other.view = vec![call("Child")];
            }
            10 => {
                other.name = "Child".into();
                other.view = vec![element("div", vec![])];
            }
            11 => {
                *children = vec![call("Child"); 2];
                children.extend(vec![call("Unknown"); 8]);
            }
            12 => {
                other.view = vec![root];
                root = element("text", vec![]);
                t.shapes.route_components.insert(other.name.clone());
            }
            13 => {
                other.view = vec![root];
                root = element("text", vec![]);
            }
            14 => {
                f.components[1].view = vec![element("row", vec![call("Other")])];
                children.push(call("Other"));
            }
            15 => {
                *children = vec![call("Child"); 2];
                children.extend(vec![call("Other"); 8]);
            }
            _ => {
                f.components[1].slot = mode != 16;
                if mode >= 18 {
                    f.components[1].view = vec![element("row", vec![yields(), yields()])]
                }
                if mode == 19 {
                    other.states.push(decl("v"));
                    other.provides.push(decl("outside"))
                }
                let Node::Use { children: fill, .. } = &mut children[0] else {
                    unreachable!()
                };
                if mode == 20 {
                    fill.push(call("App"));
                    f.components[0].states.push(decl("state"));
                } else {
                    fill.push(call("Other"));
                }
            }
        }
        f.components[0].view = vec![root];
        if mode != 2 {
            f.components.push(other);
            t.components.push(ComponentTypes::default());
        }
        test(&f, &t)
    }
}
fn boundaries() {
    for mode in 0..6 {
        let (mut f, mut t) = example(2);
        let mut extra = f.components[1].clone();
        extra.name = "Extra".into();
        let Node::Element {
            children, attrs, ..
        } = &mut f.components[0].view[0]
        else {
            unreachable!()
        };
        match mode {
            0 => {
                children.extend(vec![call("Child"); 6]);
                attrs.push(attr("width", literal()))
            }
            1 => {
                children.extend(vec![call("Ghost"); 7]);
                children.push(element("Ghost", vec![]))
            }
            2 => children.push(call("Ghost")),
            3 => {
                children.extend(vec![element("text", vec![]); 8]);
            }
            4 => {
                children.push(call("Child"));
                children.push(call("Extra"));
                extra.view = vec![call("App")];
            }
            _ => {
                children.push(call("Extra"));
                let mut mid = extra.clone();
                mid.name = "Middle".into();
                mid.view = vec![element("row", vec![call("Child"); 8])];
                f.components.push(mid);
                t.components.push(ComponentTypes::default());
                extra.view = vec![call("Middle")];
            }
        }
        f.components.push(extra);
        t.components.push(ComponentTypes::default());
        test(&f, &t)
    }
}
pub fn run() {
    boundaries();
    let (mut f, t) = example(1);
    f.components.truncate(1);
    test(&f, &t);
    f.components.clear();
    test(&f, &t);
    attributes();
    shapes();
    local();
    dag();
    sites()
}
