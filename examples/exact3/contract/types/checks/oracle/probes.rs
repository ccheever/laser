// Inside checks.rs in both harness builds so private routines stay private.
pub(crate) fn probes() {
    value_cases::run();
    attrs::run();
}
mod value_cases {
    use super::{glass_group_value, style_value};
    use crate::{
        arms,
        harvest::{arg_input::Args, ck_input::tag, record},
        infer, Ref, Scope, Shapes, Ty, TypeError,
    };
    use contract_syntax::{Expr, Span, UnOp};
    fn site(i: u32) -> Span {
        Span::at(i, 1, i, i + 2)
    }
    fn leaf(i: u32, j: u32) -> Expr {
        let at = site(j);
        match i {
            0 => Expr::Str("auto".into(), at),
            1 => Expr::Str("px".into(), at),
            2 => Expr::Number(3., at),
            3 => Expr::Bool(true, at),
            4 => Expr::None(at),
            5 => Expr::Unary(UnOp::Neg, Box::new(leaf(2, j + 10)), at),
            6 => Expr::Ident("n".into(), at),
            7 => Expr::Ident("l".into(), at),
            8 => Expr::Ident("r".into(), at),
            _ => Expr::Unary(UnOp::Neg, Box::new(leaf(6, j + 10)), at),
        }
    }
    fn status(x: Result<Ty, TypeError>) -> u32 {
        match x {
            Ok(t) => tag(&t),
            Err(e) => {
                assert_eq!(e.id, "type-branches");
                13
            }
        }
    }
    fn probe(e: &Expr, scope: &Scope, s: &Shapes) {
        for glass in [false, true] {
            let checker: fn(&Expr, &Scope, &Shapes) -> Result<Ty, TypeError> = if glass {
                glass_group_value
            } else {
                style_value
            };
            let mut q = Args::expr(e);
            q.p[2] = glass as u32;
            q.p[3..6].fill(u32::MAX);
            match e {
                Expr::Ternary(..) | Expr::Match { .. } => {
                    let (x, y) = arms(e, scope, s, checker).unwrap();
                    q.p[4] = tag(&x);
                    q.p[5] = tag(&y);
                    q.p[13] = x.unify(&y).as_ref().map_or(13, tag);
                }
                Expr::Let { value, body, .. } => {
                    assert!(matches!(&**body,Expr::Ident(n,_) if n=="bound"));
                    q.p[4] = status(infer(value, scope, s));
                    q.p[5] = status(glass_group_value(value, scope, s));
                }
                _ => q.p[3] = status(infer(e, scope, s)),
            }
            record(
                "value",
                &q.p,
                "",
                &q.names,
                "",
                "",
                status(checker(e, scope, s)),
                &[],
            );
        }
    }
    pub fn run() {
        let mut scope = Scope::default();
        scope.push(vec![
            ("n".into(), Ref::Local(0), Ty::Number),
            ("l".into(), Ref::Local(1), Ty::Enum(vec!["left".into()])),
            ("r".into(), Ref::Local(2), Ty::Enum(vec!["right".into()])),
        ]);
        let s = Shapes::default();
        let bound = |v| Expr::Let {
            name: "bound".into(),
            value: Box::new(v),
            body: Box::new(Expr::Ident("bound".into(), site(11))),
            span: site(1),
        };
        for i in 0..10 {
            probe(&leaf(i, 2), &scope, &s);
            probe(&bound(leaf(i, 2)), &scope, &s);
            for j in 0..10 {
                let x = || Box::new(leaf(i, 4));
                let y = || Box::new(leaf(j, 5));
                for e in [
                    Expr::Ternary(Box::new(leaf(3, 3)), x(), y(), site(2)),
                    Expr::Match {
                        subject: Box::new(Expr::Some(Box::new(leaf(3, 6)), site(3))),
                        var: "a".into(),
                        some: x(),
                        none: y(),
                        span: site(2),
                    },
                ] {
                    probe(&e, &scope, &s);
                    probe(&bound(e), &scope, &s);
                }
            }
        }
    }
}
mod attrs {
    use super::{check_attr, check_surface};
    use crate::{
        harvest::{
            arg_input::{Args, ATTR_IDS},
            ck_input::tag,
            record,
        },
        Ref, Scope, Shapes, Ty,
    };
    use contract_syntax::{Attr, Expr, Span};

    fn site(i: u32) -> Span {
        Span::at(i, 2, i, i + 4)
    }
    fn probe(name: &str, e: Expr, s: &Shapes, scope: &Scope) {
        let a = Attr {
            name: name.into(),
            value: e,
            span: site(1),
            written: true,
        };
        let surface = name == "surface";
        let mut q = Args::attr(&a, scope, s, surface);
        let r = if surface {
            check_surface(&a, scope, s)
        } else {
            check_attr(&a, scope, s).map(|_| vec![])
        };
        let (code, bytes) = match r {
            Err(e) => {
                let id = ATTR_IDS
                    .iter()
                    .position(|k| k == &e.id)
                    .unwrap_or_else(|| panic!("{a:?} {e:?}"));
                let pos = if e.span == a.span {
                    0
                } else {
                    1 + q.items.iter().position(|x| x.span() == e.span).unwrap()
                };
                ((pos as u32) << 8 | id as u32, e.message.into_bytes())
            }
            Ok(types) => (0, types.iter().map(|x| tag(x) as u8).collect()),
        };
        for i in 0..q.items.len() {
            if let Ok(t) = crate::infer(q.items[i], scope, s) {
                q.reply(i, &t, s)
            }
        }
        record(
            "attr",
            &q.p,
            name,
            &q.names,
            scope.component(),
            &q.owner,
            code,
            &bytes,
        )
    }

    pub fn run() {
        let mut s = Shapes::default();
        for key in ["fnName", "both"] {
            s.fns.insert(key.into(), (vec![], Ty::Number));
        }
        for key in ["wrong", "both", "local"] {
            s.actions.insert(key.into(), "Other".into());
        }
        let mut scope = Scope::default();
        scope.push(vec![("local".into(), Ref::Slot(0), Ty::Number)]);
        let test = |name, e| probe(name, e, &s, &scope);
        let ident = |name: &str, i| Expr::Ident(name.into(), site(i));
        let n = |i| Expr::Number(3., site(i));
        let word = |i| Expr::Str("text".into(), site(i));
        let boolean = |i| Expr::Bool(true, site(i));
        let named = |key: &str, i, v| Expr::NamedArg(key.into(), Box::new(v), site(i));
        for key in ["fnName", "wrong", "both", "local"] {
            test("press", ident(key, 2));
            if key != "local" {
                test("press", Expr::Call(key.into(), vec![], site(2)))
            }
        }
        for val in [n(2), word(2), boolean(2), ident("local", 2)] {
            for attr in ["press", "class", "surface", "dataTransfer", "padding"] {
                test(attr, val.clone())
            }
        }
        for cond in [n(3), word(3), boolean(3)] {
            for yes in [ident("X", 4), word(4)] {
                for no in [ident("Y", 5), word(5)] {
                    test(
                        "class",
                        Expr::Ternary(
                            Box::new(cond.clone()),
                            Box::new(yes.clone()),
                            Box::new(no),
                            site(2),
                        ),
                    )
                }
            }
        }
        for fields in [
            vec![],
            vec![word(3)],
            vec![word(3), n(4), boolean(5)],
            vec![named("x", 3, word(4)), named("y", 5, n(6))],
            vec![named("x", 3, word(4)), named("x", 5, n(6))],
            vec![word(3), named("y", 5, n(6))],
            vec![named("x", 3, word(4)), n(6)],
            vec![
                named("x", 3, word(4)),
                named("y", 5, n(6)),
                named("x", 7, boolean(8)),
            ],
        ] {
            test(
                "surface",
                Expr::Call("draw".into(), fields.clone(), site(2)),
            );
            test(
                "dataTransfer",
                Expr::Call("DataTransfer".into(), fields, site(2)),
            );
        }
    }
}
