use crate::{
    each, injects, match_arms as arms, other_each, other_injects, other_match_arms as other,
    other_owned, other_persist, other_properties, owned, persist, properties, ComponentTypes, Ref,
    Scope, Sink, Ty, Types,
};
use contract_syntax::ast::vnext::{MatchPattern as P, OutcomeSubject};
use contract_syntax::{
    Binding, Expanded, Expr, Node, OwnedRow, Owner, Param, Persist, PropertyDecl, PropertyForm,
    PropertyKind, PropertyLine, ResourceDecl, ResourceEach, Span, TypeExpr,
};
use std::collections::BTreeSet;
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
    let mut f = contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap();
    let mut child = f.components[0].clone();
    child.name = "Consumer".into();
    child.view.clear();
    let start = Span::at(1, 1, 1, 1);
    child.injects.push(Param {
        name: "x".into(),
        ty: None,
        span: start,
    });
    f.components.push(child);
    let mut types = Types::default();
    types.components.resize_with(2, ComponentTypes::default);
    types.shapes.route_components.insert("Consumer".into());
    types.shapes.tagged_enums.insert(
        "T".into(),
        vec![
            ("A".into(), vec![]),
            ("B".into(), vec![("x".into(), Ty::Number)]),
        ],
    );
    let mut sc = Scope::default();
    sc.push(vec![
        ("list".into(), Ref::Param(0), Ty::List(Box::new(Ty::String))),
        ("s".into(), Ref::Param(1), Ty::Bool),
    ]);
    let mut state = 0x670d13bfu32;
    let mut count = 0;
    for i in 0..1_000_000u32 {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = state;
        let key = name(i, x);
        let at = Span::at(i + 1, x % 100, x % 100 + 1, x % 5);
        let e = leaf(x >> 5, &key, at);
        macro_rules! same {
            ($a:expr,$b:expr) => {
                assert_eq!($a, $b, "iteration={i} seed={x} key={key:?}")
            };
        }
        let mut t = match (x >> 9) % 9 {
            0 => Ty::String,
            1 => Ty::Enum(vec!["a".into(), key.clone()]),
            2 => Ty::Unknown,
            3 => Ty::Unit,
            4 => Ty::TaggedEnum("T".into()),
            5 => Ty::Number,
            6 => Ty::Action(None),
            7 => Ty::Record(key.clone()),
            _ => Ty::Bool,
        };
        for j in 0..(x >> 23) % 4 {
            t = if x & (2 << j) != 0 {
                Ty::List(Box::new(t))
            } else {
                Ty::Option(Box::new(t))
            }
        }
        let mut ex = Expanded::default();
        let mut r = ResourceDecl {
            name: key.clone(),
            source: match (x >> 19) % 4 {
                0 => "exactViewport".into(),
                1 => "exactAccount".into(),
                2 => "exactPage".into(),
                _ => key.clone(),
            },
            args: vec![],
            identity: None,
            shape: TypeExpr::Named("number".into(), at),
            placeholder: None,
            each: None,
            pages: None,
            transient: false,
            keep: false,
            gate: None,
            span: at,
        };
        if x & 32 == 0 {
            r.each = Some(ResourceEach {
                item: key.clone(),
                list: Expr::Ident("list".into(), at),
                key: Some(e.clone()),
                span: at,
            })
        }
        same!(
            each::visible(&r, t.clone()),
            other_each::visible(&r, t.clone())
        );
        same!(each::answer(&r, &t), other_each::answer(&r, &t));
        ex.owned.push(OwnedRow {
            name: key.clone(),
            component: "Consumer".into(),
            span: at,
            shown: None,
        });
        ex.root.resources.push(r);
        let state = Binding {
            name: key.clone(),
            expr: e.clone(),
            span: at,
        };
        ex.root.states.push(state.clone());
        ex.owners.push(Owner::Root);
        ex.root.persist.push(Persist {
            name: key.clone(),
            span: at,
        });
        types.components[0].slots = vec![t.clone()];
        types.components[1].props = vec![t.clone()];
        let c = &mut f.components[0];
        c.states = vec![state];
        let mut old = Expr::Call("old".into(), vec![Expr::Ident(key.clone(), at)], at);
        if x & 64 == 0 {
            old = Expr::Some(Box::new(old), at)
        }
        c.properties = vec![PropertyDecl {
            span: at,
            kind: if x & 16 == 0 {
                PropertyKind::Always
            } else {
                PropertyKind::Clock
            },
            name: key.clone(),
            lines: vec![PropertyLine {
                span: at,
                form: PropertyForm::Expr(old),
            }],
        }];
        let sh = &types.shapes;
        let mut a = Sink::default();
        let mut b = Sink::default();
        properties::check_component_properties(c, &types.components[0], &sc, sh, &mut a);
        other_properties::check_component_properties(c, &types.components[0], &sc, sh, &mut b);
        same!(&a.errors, &b.errors);
        let mut a = Sink::default();
        let mut b = Sink::default();
        owned::host_rows_by_placement(&f, &types, &ex, &mut a);
        other_owned::host_rows_by_placement(&f, &types, &ex, &mut b);
        same!(&a.errors, &b.errors);
        let mut a = Sink::default();
        let mut b = Sink::default();
        persist::check(&f, &types, &ex, &mut a);
        other_persist::check(&f, &types, &ex, &mut b);
        same!(&a.errors, &b.errors);
        let o = (x & 128 != 0).then(|| OutcomeSubject {
            name: key.clone(),
            is_mutation: x & 4 == 0,
            gate: None,
        });
        let sub = Expr::Str(key.clone(), at);
        same!(
            format!("{:?}", arms::classify(&sub, o.as_ref(), &sc, sh)),
            format!("{:?}", other::classify(&sub, o.as_ref(), &sc, sh))
        );
        let k = match (x >> 12) % 5 {
            0 => arms::MatchKind::Unknown,
            1 => arms::MatchKind::TaggedEnum("T".into()),
            2 => arms::MatchKind::StringEnum(vec![key.clone(), "a".into()]),
            3 => arms::MatchKind::String,
            _ => arms::MatchKind::Outcome {
                name: key.clone(),
                is_mutation: x & 8 != 0,
                has_gate: x & 2 != 0,
                ok_ty: t,
            },
        };
        let pat = match (x >> 6) % 8 {
            0 => P::Wildcard,
            1 | 2 => P::StrLits(vec![
                key.clone(),
                if x & 8 == 0 { "a".into() } else { key.clone() },
            ]),
            _ => P::Variant {
                qualifier: (x & 256 != 0).then(|| key.clone()),
                variant: ["A", "B", "Ok", "Failed", "Pending", "Idle", &key][(x as usize >> 2) % 7]
                    .into(),
                bindings: vec![key.clone(); (x >> 20) as usize % 3],
            },
        };
        let mut ca = BTreeSet::new();
        if x & 2 == 0 {
            ca.insert(key.clone());
        }
        let mut cb = ca.clone();
        let mut wa = x % 13 == 0;
        let mut wb = wa;
        same!(
            arms::check_arm_pattern(&k, &pat, at, sh, &mut ca, &mut wa),
            other::check_arm_pattern(&k, &pat, at, sh, &mut cb, &mut wb)
        );
        same!((&ca, wa), (&cb, wb));
        same!(
            arms::check_exhaustive(&k, &ca, wa, at, sh),
            other::check_exhaustive(&k, &cb, wb, at, sh)
        );
        let mut a = Sink::default();
        let mut b = Sink::default();
        arms::check_view_let(&key, &e, &[], at, &sc, sh, &mut a);
        other::check_view_let(&key, &e, &[], at, &sc, sh, &mut b);
        same!(a.errors, b.errors);
        let mut nodes = vec![
            Node::Use {
                name: "Consumer".into(),
                args: vec![],
                children: vec![],
                span: at
            };
            1 + (x >> 16) as usize % 3
        ];
        if x & 64 != 0 {
            nodes = vec![Node::Let {
                name: key.clone(),
                value: e.clone(),
                body: nodes,
                span: at,
            }]
        }
        nodes.insert(
            0,
            Node::Each {
                tag: 1,
                var: key.clone(),
                index: None,
                list: Expr::Ident("list".into(), at),
                key: Expr::Bool(true, at),
                body: vec![],
                span: at,
            },
        );
        let provides = vec![Binding {
            name: "x".into(),
            expr: if x & 4 != 0 {
                Expr::Bool(true, at)
            } else {
                Expr::Str(key.clone(), at)
            },
            span: at,
        }];
        let closed = BTreeSet::new();
        same!(
            injects::check_injects(&nodes, &provides, &sc, &types, &f, &closed),
            other_injects::check_injects(&nodes, &provides, &sc, &types, &f, &closed)
        );
        let missing = crate::pa::k::missing();
        assert!(
            missing.is_empty(),
            "iteration={i} seed={x} skipped {missing:?}"
        );
        count += 1
    }
    println!("{count}")
}
