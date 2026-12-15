use super::*;
use crate::{uses, ComponentTypes, Ref, Scope, Sink, Types};
use contract_syntax::{Attr, Binding, File, Node, Param, TypeExpr};

#[cfg(record_vectors)]
fn bytes(v: &[usize]) -> Vec<u8> {
    v.iter().flat_map(|&n| (n as u32).to_le_bytes()).collect()
}
#[cfg(record_vectors)]
pub fn words(key: &str, p: &[u32], v: &[usize]) {
    record(key, p, "", "", "", "", 0, &bytes(v))
}
#[cfg(record_vectors)]
pub fn plan(
    f: &File,
    t: Option<&Types>,
    name: &str,
    args: &[Attr],
    actions: bool,
    id: usize,
    ops: &[usize],
) {
    let x = input::uses(f, t, args, actions);
    record("uses", &x.p, &x.a, name, "", "", id as u32, &bytes(ops))
}
#[cfg(record_vectors)]
pub fn preferred(
    file: &File,
    mode: u32,
    errors: &[TypeError],
    fault: bool,
    independent: usize,
    explained: &[Span],
    code: u32,
    v: &[usize],
) {
    let x = input::precedence(file, mode, errors, fault, independent, explained);
    record("prefer", &x.p, &x.a, "", "", "", code, &bytes(v))
}
#[cfg(record_vectors)]
pub fn argument(name: &str, want: &Ty, t: &Ty, suffix: &str, e: &TypeError) {
    assert_eq!(e.id, "type-prop");
    record(
        "argument",
        &[0],
        name,
        &want.to_string(),
        &t.to_string(),
        suffix,
        1,
        e.message.as_bytes(),
    )
}
#[cfg(record_vectors)]
pub fn view(n: &Node, scope: &Scope, sh: &Shapes, v: &[usize], result: &Result<(), TypeError>) {
    let x = input::view_input(n, scope, sh, false);
    let (code, output) = match result {
        Err(_) if matches!(n, Node::Use { .. }) => (0, bytes(v)),
        Err(e) if x.fault.as_ref() == Some(e) => (1, vec![]),
        Err(e) if e.id == "type-each-list" => (2, e.message.as_bytes().to_vec()),
        Err(e) if e.id == "type-match-subject" => (3, e.message.as_bytes().to_vec()),
        Err(e) => panic!("{e:?}"),
        Ok(_) => (0, bytes(v)),
    };
    record("view", &x.p, &x.ty.to_string(), "", "", "", code, &output)
}
fn val() -> Expr {
    Expr::Bool(true, site(15))
}
fn key(s: &str) -> Expr {
    Expr::Ident(s.into(), site(25))
}
fn call(s: &str) -> Expr {
    Expr::Call(s.into(), vec![], site(27))
}
fn bool_ty() -> TypeExpr {
    TypeExpr::Named("bool".into(), site(4))
}
fn typed(e: Expr) -> Expr {
    Expr::Typed(Box::new(e), bool_ty(), site(20))
}
fn bind(name: &str, expr: Expr) -> Binding {
    Binding {
        name: name.into(),
        expr,
        span: site(7),
    }
}
fn arg(name: &str, value: Expr, i: u32) -> Attr {
    Attr {
        name: name.into(),
        value,
        span: site(i),
        written: true,
    }
}
fn node(name: &str, args: Vec<Attr>) -> Node {
    Node::Use {
        name: name.into(),
        args,
        children: vec![],
        span: site(25),
    }
}
fn file() -> File {
    contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap()
}
fn base() -> (File, Types) {
    let mut f = file();
    let mut c = f.components[0].clone();
    c.name = "Card".into();
    c.span = site(10);
    c.props.push(Param {
        name: "title".into(),
        ty: Some(bool_ty()),
        span: site(11),
    });
    f.components.push(c);
    let mut t = Types::default();
    t.components.resize_with(2, ComponentTypes::default);
    t.components[1].props.push(Ty::Bool);
    (f, t)
}
fn actions() {
    let (f, t) = base();
    for e in [
        key("x"),
        call("x"),
        val(),
        Expr::Ternary(
            Box::new(val()),
            Box::new(key("x")),
            Box::new(key("x")),
            site(5),
        ),
        Expr::None(site(7)),
    ] {
        for e in [&e, &typed(e.clone()), &typed(typed(e.clone()))] {
            for provided in [false, true] {
                for computed in [false, true] {
                    let name = "a$a☃";
                    let r = uses::check_action_binding(name, e, site(1), computed, provided);
                    #[cfg(record_vectors)]
                    {
                        let (code, s) = match r {
                            Ok(()) => (0, String::new()),
                            Err(err) => (
                                match err.id {
                                    "type-action-prop-shape" => 1,
                                    "type-action-provide-shape" => 2,
                                    _ => unreachable!(),
                                },
                                err.message,
                            ),
                        };
                        record(
                            "binding",
                            &input::binding(e, computed, provided),
                            name,
                            "",
                            "",
                            "",
                            code,
                            s.as_bytes(),
                        )
                    }
                    #[cfg(not(record_vectors))]
                    println!("binding {r:?}");
                }
            }
            for r in [
                Ref::Slot(0),
                Ref::Param(0),
                Ref::Derive(0),
                Ref::Action(0),
                Ref::Prop(0),
                Ref::Local(0),
            ] {
                for ty in [Ty::Action(None), Ty::Bool, Ty::Action(Some(vec![]))] {
                    let mut sc = Scope::default();
                    sc.push(vec![("x".into(), r, ty)]);
                    let answer = uses::computed_action(e, &sc, &t, &f);
                    #[cfg(record_vectors)]
                    {
                        let (x, _) = input::computed(e, &sc, &f);
                        record(
                            "computed",
                            &x.p,
                            &x.a,
                            sc.component(),
                            "",
                            "",
                            answer as u32,
                            &[],
                        )
                    }
                    #[cfg(not(record_vectors))]
                    println!("computed {answer}");
                }
            }
        }
    }
}
fn children() {
    for mode in 0..6 {
        let (mut f, mut t) = base();
        let c = &mut f.components[1];
        let expr = match mode {
            0 => key("title"),
            1 => val(),
            2 => call("title"),
            3 => key("d"),
            4 => typed(key("title")),
            _ => val(),
        };
        c.derives = vec![
            bind("first", val()),
            bind(if mode == 5 { "else" } else { "d" }, expr),
        ];
        c.view = vec![node(
            "Nested",
            vec![arg("title", key("first"), 9), arg("action", key("d"), 10)],
        )];
        t.components[1].derives = vec![Ty::Unknown, Ty::Action(None)];
        t.components[1].props[0] = Ty::Action(None);
        let mut scope = t.component_scope(c, &t.components[1]);
        if mode == 5 {
            scope.push(vec![("d".into(), Ref::Derive(1), Ty::Action(None))])
        }
        let e = key("d");
        let answer = uses::computed_action(&e, &scope, &t, &f);
        #[cfg(record_vectors)]
        {
            let (x, _) = input::computed(&e, &scope, &f);
            record("computed", &x.p, &x.a, scope.component(), "", "", 3, &[]);
            let ds =
                contract_syntax::inline::resolved_derives(&f.components[1]).unwrap_or_default();
            let x = input::resolved(&ds);
            let selected = ds.iter().position(|(d, _)| d.name == "d");
            record(
                "computed",
                &x.p,
                &x.a,
                "d",
                "",
                "",
                selected.map_or(1, |i| i as u32 + 2),
                &[],
            );
            if let Some(j) = selected {
                let expr = &ds[j].1;
                let observed = uses::check_action_binding(
                    "d",
                    expr,
                    e.span(),
                    uses::computed_action(expr, &scope, &t, &f),
                    false,
                );
                record(
                    "computed",
                    &[2, observed.is_err() as u32],
                    "",
                    "",
                    "",
                    "",
                    answer as u32,
                    &[],
                );
            }
        }
        #[cfg(not(record_vectors))]
        println!("child {answer}")
    }
}
fn exercise(f: &File, t: &Types, sc: &Scope, errors: Vec<TypeError>, independent: usize) {
    #[cfg(record_vectors)]
    {
        let c = &f.components[0];
        let mut ct = crate::ComponentTypes::default();
        let _ = crate::component::refine_params_from_view(
            &c.view,
            sc,
            c,
            &crate::actions::Names::new(c),
            &mut ct,
            &t.shapes,
            &mut vec![],
        );
    }
    let mut sink = Sink::default();
    uses::check_uses(&f.components[0].view, sc, t, f, &mut sink);
    let mut ex = contract_syntax::expand(&file()).unwrap();
    ex.root = f.components[0].clone();
    let result = uses::prefer_call_sites(errors, independent, f, t, &ex);
    #[cfg(not(record_vectors))]
    println!("uses {:?} {result:?}", sink.errors);
}
fn error(id: &'static str, span: Span) -> TypeError {
    TypeError {
        id,
        message: format!("failure {id}"),
        span,
    }
}
fn names() {
    for mode in 0..22 {
        let (mut f, mut t) = base();
        let mut name = "Card";
        let mut args = vec![arg("title", val(), 1)];
        match mode {
            0 => args.clear(),
            1 => args[0].name = "titl".into(),
            2 => args[0].name = "unknown".into(),
            3 => args[0].value = Expr::Str("not boolean".into(), site(2)),
            4 => args[0].value = key("absent"),
            5 => args.push(arg("odd", val(), 2)),
            6 => args.insert(0, arg("title", key("bad"), 3)),
            7 => name = "Cart",
            8 => args.extend([arg("odd", val(), 5), arg("title", val(), 6)]),
            9 => {
                t.components[1].props[0] = Ty::Action(None);
                args[0].value = key("apply")
            }
            10 => {
                t.components[1].props[0] = Ty::Action(None);
            }
            11 => {
                let mut c = f.components[1].clone();
                c.props.clear();
                f.components.push(c);
                t.components.push(ComponentTypes::default())
            }
            12 => {
                t.components[1].props[0] = Ty::Option(Box::new(Ty::String));
                args[0].value = Expr::None(site(1))
            }
            13..=17 => {
                f.components[1].props.push(Param {
                    name: "label".into(),
                    ty: Some(bool_ty()),
                    span: site(20),
                });
                t.components[1].props.push(Ty::Bool);
                if mode == 14 {
                    args.insert(0, arg("label", val(), 2))
                }
                if mode == 15 {
                    args[0].name = "titl".into()
                }
                if mode == 16 {
                    args.push(arg("labl", val(), 3))
                }
                if mode == 17 {
                    args.insert(0, arg("label", Expr::Number(3.0, site(5)), 4))
                }
            }
            19 => args.extend([arg("foo", val(), 5), arg("bad", val(), 6)]),
            20 => {
                f.components[0].span = site(10);
                args[0].name = "unknown".into()
            }
            21 => {
                f.components[1].props[0].name = "?".into();
                args = vec![arg("?", Expr::Number(0., site(3)), 2)]
            }
            _ => {}
        }
        let mut sc = Scope::default();
        sc.push(vec![("apply".into(), Ref::Action(0), Ty::Action(None))]);
        let mut n = node(name, args);
        if mode == 7 {
            let Node::Use { children, .. } = &mut n else {
                unreachable!()
            };
            children.push(node("Other", vec![]))
        }
        f.components[0].view = vec![n];
        let mut errs = vec![
            error("syntax-missing-prop", site(25)),
            error("type-missing-prop", site(28)),
            error("type-prop", site(10)),
            error("type-child", site(13)),
            error("type-source", site(12)),
            error("type-below", site(7)),
        ];
        for i in 0..3 {
            exercise(&f, &t, &sc, errs.clone(), i);
            errs.extend([
                error("type-action-provide-shape", site(13)),
                error("type-action-prop-shape", site(12)),
                error("type-action-signature", site(11)),
                error("syntax-call-target", site(10)),
            ])
        }
    }
}
fn views() {
    let (mut f, t) = base();
    let mut scope = Scope::default();
    scope.push(vec![
        ("items".into(), Ref::Local(0), Ty::List(Box::new(Ty::Bool))),
        (
            "values".into(),
            Ref::Local(1),
            Ty::BoundedList(Box::new(Ty::Bool), 5),
        ),
        ("pending".into(), Ref::Local(2), Ty::Unknown),
    ]);
    let body = vec![node("Card", vec![arg("title", key("x"), 2)])];
    for value in [
        val(),
        key("items"),
        key("values"),
        key("pending"),
        key("error"),
        Expr::Some(Box::new(val()), site(9)),
        Expr::None(site(4)),
    ] {
        f.components[0].view = vec![
            Node::Each {
                tag: 0,
                var: "x".into(),
                index: Some("i".into()),
                list: value.clone(),
                key: key("i"),
                body: body.clone(),
                span: site(2),
            },
            Node::Match {
                tag: 1,
                subject: value.clone(),
                some: ("x".into(), body.clone()),
                none: body.clone(),
                span: site(4),
            },
            Node::Let {
                name: "x".into(),
                value: value.clone(),
                body: body.clone(),
                span: site(3),
            },
            Node::MatchArms {
                tag: 2,
                subject: value,
                outcome: None,
                arms: vec![
                    contract_syntax::ViewMatchArm {
                        pattern: contract_syntax::ast::vnext::MatchPattern::StrLits(vec![
                            "a".into()
                        ]),
                        body: body.clone(),
                        span: site(20)
                    };
                    2
                ],
                span: site(19),
            },
        ];
        exercise(&f, &t, &scope, vec![], 0)
    }
    f.components[0].view = vec![
        Node::When {
            tag: 0,
            cond: val(),
            then: body.clone(),
            otherwise: body.clone(),
            span: site(3),
        },
        Node::WithStyle {
            attrs: vec![],
            body: body.clone(),
            span: site(3),
        },
        Node::Section {
            name: "s".into(),
            attrs: vec![],
            when: None,
            body: body.clone(),
            span: site(3),
        },
        Node::Element {
            tag: "text".into(),
            attrs: vec![],
            positional: vec![],
            instance: 0,
            children: body,
            span: site(2),
        },
        Node::Empty(site(2)),
        Node::Slot {
            name: None,
            span: site(3),
        },
        Node::Hole(site(4)),
        Node::Children { span: site(3) },
    ];
    exercise(&f, &t, &scope, vec![], 0)
}
fn provisional() {
    let (mut f, t) = base();
    for mode in 0..10 {
        let c = &mut f.components[0];
        c.props = vec![Param {
            name: "p".into(),
            ty: Some(bool_ty()),
            span: site(4),
        }];
        c.injects = vec![Param {
            name: "i".into(),
            ty: None,
            span: site(5),
        }];
        c.states = vec![bind("s", val()), bind("k", key("s"))];
        let tail = match mode {
            0 => val(),
            1 => key("d0"),
            2 => key("k"),
            3 => key("bad"),
            4 => key("p"),
            5 => key("i"),
            6 => Expr::None(site(2)),
            7 => Expr::List(vec![val()], site(4)),
            8 => Expr::Number(1., site(7)),
            _ => Expr::Some(Box::new(key("d0")), site(3)),
        };
        c.derives = vec![
            bind("d0", key("d1")),
            bind("d1", key("d2")),
            bind("d2", tail),
            bind("other", key("d1")),
        ];
        c.view = vec![node("Card", vec![arg("title", key("d0"), 1)])];
        #[cfg(record_vectors)]
        uses::provisional_scope(c, &t, true);
        exercise(
            &f,
            &t,
            &Scope::default(),
            vec![error("type-child", site(19))],
            0,
        )
    }
}
pub fn run() {
    actions();
    children();
    names();
    views();
    provisional()
}
