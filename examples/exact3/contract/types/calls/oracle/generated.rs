// These APIs receive already parsed trees and UTF-8 identifiers. Generate
// nested syntax directly so a parser refusal cannot hide a type-check case.
use crate::{
    actions, calls, other_actions, other_calls, other_posts, other_tasks, posts, tasks,
    ComponentTypes, Ref, Scope, Sink, Ty, Types,
};
use contract_syntax::{
    Action, Binding, Component, Expanded, Expr, Instance, Owner, Param, Sequence, Span, Stmt, UnOp,
};
fn name(i: u32, x: u32) -> String {
    match i % 19 {
        0 => String::new(),
        1 => "a\0雪?".into(),
        2 => "r\n\r\t".into(),
        3 => "item".into(),
        4 => "a".repeat(64),
        5 => "b".repeat(65),
        6 => "@capture:z".into(),
        7 => "now".into(),
        8 => "empty".into(),
        9 => "round".into(),
        10 => "exactSurface".into(),
        11 => "roun".into(),
        12 => format!("x#{}", x % 11),
        13 => format!("h{}!", char::from_u32(x % 128).unwrap()),
        14 => format!("a{}", char::from_u32(x % 0x110000).unwrap_or('Ø')),
        _ => format!("{x:x}"),
    }
}
fn leaf(x: u32, key: &str, at: Span) -> Expr {
    match x % 6 {
        0 => Expr::Str(key.into(), at),
        1 => Expr::Bool(x & 16 == 0, at),
        2 => Expr::None(at),
        3 => Expr::Ident(key.into(), at),
        _ => Expr::Number(x as f64, at),
    }
}
pub fn run() {
    let mut file = contract_syntax::parse("component App\n  view\n    text \"ok\"\n").unwrap();
    let mut sc = Scope::default();
    sc.push(vec![("item".into(), Ref::Local(0), Ty::Number)]);
    let mut types = Types::default();
    types.shapes.collections = Some(Default::default());
    let sh = &types.shapes;
    let mut state = 0x42ca1927u32;
    let mut ex = Expanded::default();
    ex.instances = ["root", "child"]
        .into_iter()
        .map(|s| Instance {
            component: s.into(),
            parent: None,
            span: None,
        })
        .collect();
    ex.owners.push(Owner::Instance);
    ex.state_instances.push(1);
    let mut count = 0;
    for i in 0..1_000_000u32 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = state;
        let key = name(i, x);
        let name = key.as_str();
        let at = Span::at(i + 1, x % 100, x % 100 + 2, x % 7);
        let other = Span::at((x % 3) + i, x % 71, x % 71 + 1, x % 5);
        let e = leaf(x >> 3, name, at);
        let id = Expr::Ident(key.clone(), at);
        macro_rules! same {
            ($a:expr,$b:expr) => {
                assert_eq!($a, $b, "iteration={i} seed={x} key={name:?} expr={e:?}")
            };
        }
        same!(
            calls::unknown_function(name, &sc, sh, at),
            other_calls::unknown_function(name, &sc, sh, at)
        );
        same!(
            calls::unquoted_token(UnOp::Neg, &id, &sc, other),
            other_calls::unquoted_token(UnOp::Neg, &id, &sc, other)
        );
        let n = Expr::Number(x as f64, at);
        for args in [
            &[Expr::Bool(x & 4 == 0, at)][..],
            &[n.clone()][..],
            &[][..],
            &[e.clone()][..],
        ] {
            same!(
                calls::infer_call("round", args, at, &sc, sh),
                other_calls::infer_call("round", args, at, &sc, sh)
            )
        }
        let mut c = Component::default();
        c.name = key.clone();
        c.sequences.push(Sequence {
            name: key.clone(),
            gate: Some(e.clone()),
            key: None,
            tracks: if x & 16 == 0 {
                Expr::List(vec![e.clone()], at)
            } else {
                e.clone()
            },
            options: vec![],
            ended: None,
            span: at,
        });
        let mut a = Sink::default();
        let mut b = Sink::default();
        tasks::sequences::check(&c, true, &sc, sh, &mut a);
        other_tasks::sequences::check(&c, true, &sc, sh, &mut b);
        same!(a.errors, b.errors);
        same!(
            tasks::child_owns(name, &c),
            other_tasks::child_owns(name, &c)
        );
        ex.requests.clear();
        ex.requests
            .insert(key.clone(), (Owner::Instance, (x >> 6) % 2));
        let mut read = id.clone();
        for _ in 0..(x >> 10) % 5 {
            read = Expr::Some(Box::new(read), at)
        }
        ex.root.states = vec![Binding {
            name: key.clone(),
            expr: read,
            span: other,
        }];
        same!(
            tasks::starts_from_request(&ex),
            other_tasks::starts_from_request(&ex)
        );
        let call = Stmt::Call {
            action: "take".into(),
            args: vec![n.clone()],
            authored: 1,
            curried: 0,
            binding: None,
            span: at,
            body: vec![],
        };
        let action = |label: &str, body: Vec<Stmt>| Action {
            name: label.into(),
            params: vec![],
            body,
            requires: vec![],
            span: at,
        };
        let mut target = action("take", vec![]);
        target.params.push(Param {
            name: "p".into(),
            ty: None,
            span: at,
        });
        let mut source = action("entry", vec![call.clone()]);
        c.actions = vec![target, source.clone()];
        let mut ct = ComponentTypes::default();
        ct.actions = vec![vec![Ty::Number], vec![]];
        macro_rules! lifted {
            ($act:ident,$fun:ident) => {{
                let names = $act::Names::new(&c);
                let rows = [Ty::Bool];
                let bindings = $fun::Bindings {
                    curried: Default::default(),
                    component_params: &[Some(&rows), None],
                };
                $fun::check(&call, true, &names, &ct, &sc, sh, &bindings)
            }};
        }
        same!(lifted!(actions, calls), lifted!(other_actions, other_calls));
        let mut left = ct.clone();
        let mut right = ct.clone();
        left.actions[0][0] = Ty::Unknown;
        right.actions[0][0] = Ty::Unknown;
        calls::refine(&c, &mut left, &types);
        other_calls::refine(&c, &mut right, &types);
        same!(left, right);
        c.actions[0].params[0].name = key.clone();
        same!(calls::captures(&c), other_calls::captures(&c));
        let r = match x % 4 {
            0 => Ref::Action(0),
            1 => Ref::Param(1),
            2 => Ref::Index(0),
            _ => Ref::Local(0),
        };
        same!(
            actions::locate(&c, sh, &sc, name, r, at, other),
            other_actions::locate(&c, sh, &sc, name, r, at, other)
        );
        c.states.push(Binding {
            name: "slot".into(),
            expr: n.clone(),
            span: at,
        });
        ct.slots
            .push(if x & 2 == 0 { Ty::Unknown } else { Ty::Number });
        source.body = vec![
            Stmt::Assign {
                target: "slot".into(),
                expr: n.clone(),
                span: at,
            },
            Stmt::If {
                cond: Expr::Bool(x & 8 == 0, at),
                then: vec![Stmt::Assign {
                    target: "slot".into(),
                    expr: if x & 4 == 0 { e.clone() } else { n.clone() },
                    span: at,
                }],
                otherwise: vec![Stmt::More {
                    target: key.clone(),
                    span: other,
                }],
                span: at,
            },
            Stmt::Let {
                name: "early".into(),
                expr: if x & 16 == 0 { id.clone() } else { n.clone() },
                span: at,
            },
            Stmt::Let {
                name: key.clone(),
                expr: e.clone(),
                span: other,
            },
            Stmt::Command {
                name: "postMessage".into(),
                args: vec![n, Expr::Str(key.clone(), at)],
                span: at,
            },
        ];
        macro_rules! check {
            ($act:ident,$fun:ident) => {{
                let names = $act::Names::new(&c);
                let mut out = ct.clone();
                let mut s = Sink::default();
                let ids = $act::check_body(
                    &source,
                    &sc,
                    &names,
                    &mut out,
                    sh,
                    &$fun::Bindings::default(),
                    &mut s,
                );
                (ids, out, s.errors)
            }};
        }
        same!(check!(actions, calls), check!(other_actions, other_calls));
        file.components[0].actions = vec![source];
        let mut a = Sink::default();
        let mut b = Sink::default();
        posts::check_targets(&file, &Default::default(), &mut a);
        other_posts::check_targets(&file, &Default::default(), &mut b);
        same!(a.errors, b.errors);
        let missing = crate::ca::k::missing();
        assert!(
            missing.is_empty(),
            "iteration={i} seed={x} skipped {missing:?}"
        );
        count += 1;
    }
    println!("{count}");
}
