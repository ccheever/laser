use crate::harvest::{input, record, site};
use contract_syntax::{BinOp, UnOp};
pub(crate) fn sample_guards() {
    let f = contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap();
    let types = Types::default();
    let mut sink = Sink::default();
    let ch = Checker {
        file: &f,
        types: &types,
        by_target: Default::default(),
        fn_summaries: Default::default(),
        sink: &mut sink,
    };
    let s = site(1);
    let scope = Scope::default();
    let ident = |n: &str| Expr::Ident(n.into(), s);
    let x = ident("x");
    let y = ident("y");
    let num = |n| Expr::Number(n, s);
    let bin =
        |op, a: &Expr, b: &Expr| Expr::Binary(op, Box::new(a.clone()), Box::new(b.clone()), s);
    let ops = [
        BinOp::Ge,
        BinOp::Gt,
        BinOp::Le,
        BinOp::Lt,
        BinOp::Eq,
        BinOp::Ne,
        BinOp::Add,
    ];
    let call = |name: &str, args| Expr::Call(name.into(), args, s);
    let var = |num| VarFact {
        num,
        seq: SeqFact::Unknown,
    };
    let range = Interval::from_range;
    let mut env = FactEnv::from([
        ("x".into(), var(range(-10., 10.))),
        ("y".into(), var(range(2., 3.))),
    ]);
    let narrow = |cond: &Expr, truth, env: &FactEnv| {
        if truth {
            ch.narrow_true(cond, env, &scope)
        } else {
            ch.narrow_false(cond, env, &scope)
        }
    };
    // Distinguish the effective comparison from the bounds the
    // reference checker actually installs on a known finite input.
    let mut guards = std::collections::BTreeSet::new();
    let mut sample = |cond: &Expr, truth, action: u32| {
        let (p, a, b, c) = input::guard(cond, truth, strip_typed);
        if !guards.insert((p, a.to_string(), b.to_string(), c.to_string())) {
            return;
        }
        let result = narrow(cond, truth, &env);
        let fact = result.get("x").unwrap().to_owned();
        let side = matches!(cond,Expr::Binary(_,a,..) if !matches!(a.as_ref(),Expr::Ident(..)|Expr::Member(..)|Expr::Call(..)))
            as u32;
        let code = if action != 0 {
            action
        } else if fact.seq != SeqFact::Unknown {
            2 + fact.seq as u32 + 2 * side
        } else if fact != env.get("x").unwrap().to_owned() {
            let v = narrow(cond, true, &env).get("x").unwrap().to_owned().num;
            let k = if v.lo == 2. && v.hi == 3. {
                5
            } else if v.lo == 2. {
                1
            } else if v.lo > 2. {
                2
            } else if v.hi == 3. {
                3
            } else {
                4
            };
            16 + side * 8 + k
        } else {
            0
        };
        record("guard", &p, a, b, c, "", code, &[]);
    };
    for truth in [true, false] {
        for cond in [
            x.clone(),
            call("isEmpty", vec![x.clone()]),
            call("isEmpty", vec![]),
            call("isEmpty", vec![x.clone(), y.clone()]),
            call("isEmpty", vec![num(0.)]),
            call("other", vec![x.clone()]),
        ] {
            sample(&cond, truth, 0);
        }
        let test = bin(BinOp::Gt, &x, &num(0.));
        sample(&Expr::Unary(UnOp::Not, Box::new(test.clone()), s), truth, 1);
        for op in [BinOp::Or, BinOp::And] {
            let cond = bin(op, &test, &test);
            let action = if narrow(&cond, truth, &env) != env {
                2
            } else {
                0
            };
            sample(&cond, truth, action);
        }
        for op in ops {
            for v in [
                Expr::Str("".into(), s),
                Expr::Str("a".into(), s),
                Expr::List(vec![], s),
                num(2.),
                num(0.),
            ] {
                for (a, b) in [(&x, &v), (&v, &x)] {
                    if matches!(v, Expr::Number(..)) {
                        // Read direction using a non-singleton right hand side below.
                        let k = match op {
                            BinOp::Eq if truth => 5,
                            BinOp::Ge => 1,
                            BinOp::Gt => 2,
                            BinOp::Le => 3,
                            BinOp::Lt => 4,
                            _ => 0,
                        };
                        let act = if k == 0 {
                            0
                        } else if matches!(a, Expr::Ident(..)) {
                            16 + k
                        } else {
                            24 + [0, 3, 4, 1, 2, 5][k as usize]
                        };
                        sample(&bin(op, a, b), truth, act)
                    } else {
                        sample(&bin(op, a, b), truth, 0)
                    }
                }
            }
            sample(&bin(op, &x, &y), truth, 0);
            for obj in [
                Expr::Member(Box::new(x.clone()), "length".into(), s),
                Expr::Member(Box::new(x.clone()), "width".into(), s),
                call("length", vec![x.clone()]),
                call("length", vec![num(1.)]),
                call("length", vec![]),
                call("length", vec![x.clone(), y.clone()]),
                call("bad", vec![x.clone()]),
            ] {
                for n in [-1., -0., 0., 0.5, 1., 2., f64::NAN] {
                    sample(&bin(op, &obj, &num(n)), truth, 0);
                    sample(&bin(op, &num(n), &obj), truth, 0);
                }
            }
        }
    }
    for (index, op) in ops[..5].iter().enumerate() {
        for truth in [true, false] {
            if !truth && index == 4 {
                continue;
            }
            for cur in [
                Interval::top(),
                Interval::finite_any(),
                range(-1., 1.),
                range(0., 4.),
                range(-3., -0.),
                Interval::point(-0.),
            ] {
                for bound in [
                    Interval::top(),
                    range(2., 4.),
                    range(-4., -2.),
                    range(-3., 2.),
                    Interval::point(-0.),
                    Interval::point(0.),
                    Interval::point(f64::MAX),
                    Interval::point(f64::MIN),
                ] {
                    env.insert("x".into(), var(cur));
                    env.insert("y".into(), var(bound));
                    let p = input::pair(
                        input::cmp(*op),
                        (cur.lo, cur.hi, cur.not_nan, truth as u32),
                        (bound.lo, bound.hi, bound.not_nan, 0),
                    );
                    let v = narrow(&bin(*op, &x, &y), truth, &env)
                        .get("x")
                        .unwrap()
                        .to_owned()
                        .num;
                    let mut out = vec![];
                    if bound.is_finite() && (truth || cur.not_nan) {
                        out.extend(v.lo.to_le_bytes());
                        out.extend(v.hi.to_le_bytes())
                    } else {
                        assert_eq!(v, cur)
                    }
                    record("narrow", &p, "", "", "", "", (!out.is_empty()) as u32, &out);
                }
            }
        }
    }
}

fn raw(v: VarFact) -> input::Fact {
    (v.num.lo, v.num.hi, v.num.not_nan, v.seq as u32)
}
fn result(p: &[u32], name: &str, data: &[u8], v: VarFact) {
    let mut out = Vec::new();
    out.extend(v.num.lo.to_le_bytes());
    out.extend(v.num.hi.to_le_bytes());
    crate::harvest::record_raw(
        "eval",
        p,
        name,
        "",
        "",
        data,
        v.num.not_nan as u32 | (v.seq as u32) << 1,
        &out,
    );
}
pub(crate) fn sample_eval() {
    use input::{eval, RAW};
    let f = contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap();
    let s = site(1);
    let mut types = Types::default();
    let mut sink = Sink::default();
    let x = Expr::Ident("x".into(), s);
    let y = Expr::Ident("y".into(), s);
    let num = |n| Expr::Number(n, s);
    let st = |v: &str| Expr::Str(v.into(), s);
    let neg = |e: &Expr| Expr::Unary(UnOp::Neg, Box::new(e.clone()), s);
    let member = |e: &Expr, k: &str| Expr::Member(Box::new(e.clone()), k.into(), s);
    let blank = Scope::default();
    let empty = FactEnv::default();
    let make = |num, seq| VarFact { num, seq };
    let unknown = VarFact::default();
    let point = |n| make(Interval::point(n), SeqFact::Unknown);
    let nonempty = make(Interval::top(), SeqFact::NonEmpty);
    let list = |n| Ty::BoundedList(Box::new(Ty::Number), n);
    let mut cases = vec![
        vec![],
        vec![9],
        vec![3],
        vec![4],
        vec![1, 255],
        vec![5, 3],
        vec![0, 1],
        vec![2, 0, 0, 0, 0],
        vec![2, 1, 0, 0, 0, 255],
        vec![2, 1, 0, 0, 0, 97],
        vec![6, 0, 0, 0, 0],
        vec![6, 1, 0, 0, 0, 4],
        vec![7, 1, 0, 0, 0, 4],
        vec![6, 1, 0, 0, 0, 3, 4],
        vec![6, 2, 0, 0, 0, 3, 255],
        vec![6, 255, 255, 255, 255],
    ];
    for depth in [63, 64, 65] {
        let mut bytes = vec![6, 1, 0, 0, 0];
        bytes.extend(vec![5; depth]);
        bytes.push(3);
        cases.push(bytes)
    }
    for n in [0.0f64, -0., -2.25, 1., f64::MAX, f64::INFINITY, f64::NAN] {
        let mut v = vec![0];
        v.extend(n.to_le_bytes());
        cases.push(v.clone());
        v.push(0);
        cases.push(v);
    }
    for ty in [Ty::String, Ty::Number] {
        for bytes in &cases {
            types
                .shapes
                .static_data
                .insert("x".into(), (ty.clone(), bytes.clone().into()));
            let ch = Checker {
                file: &f,
                types: &types,
                by_target: Default::default(),
                fn_summaries: Default::default(),
                sink: &mut sink,
            };
            let mut p = eval(4, RAW, RAW);
            p[11] = 2;
            p[12] = input::tag(&ty);
            result(&p, "", bytes, ch.eval_fact(&x, &empty, &blank));
        }
    }
    types.shapes.static_data.clear();
    let names = [
        "floor",
        "ceil",
        "round",
        "min",
        "max",
        "concat",
        "map",
        "sortBy",
        "toUpperCase",
        "toLowerCase",
        "length",
        "toString",
        "trim",
        "filter",
        "slice",
        "replaceAll",
        "split",
        "escapeHtml",
        "toFixed",
        "user",
        "unknown",
    ];
    for name in names {
        types.shapes.fns.insert(
            name.into(),
            (vec![Ty::Number, Ty::String, Ty::Number], Ty::Number),
        );
    }
    types.shapes.map.insert(
        "R".into(),
        vec![("num".into(), Ty::Number), ("ref".into(), Ty::Number)],
    );
    let r = ScalarRefinement {
        target: RefinementTarget::ShapeField {
            shape: "R".into(),
            field: "ref".into(),
        },
        kind: RefinementKind::Range { min: 2., max: 5. },
        span: s,
    };
    let ch = Checker {
        file: &f,
        types: &types,
        by_target: [(r.target.clone(), &r)].into_iter().collect(),
        fn_summaries: names
            .iter()
            .take(names.len() - 1)
            .map(|n| (n.to_string(), point(41.)))
            .collect(),
        sink: &mut sink,
    };
    let read = |e: &Expr| ch.eval_fact(e, &empty, &blank);
    for n in [1., -0., f64::NAN, f64::INFINITY] {
        result(&eval(1, (n, 0., false, 0), RAW), "", &[], read(&num(n)))
    }
    result(&eval(4, RAW, RAW), "", &[], read(&x));
    result(&eval(0, RAW, RAW), "", &[], read(&Expr::Bool(true, s)));
    for (e, n) in [
        (st(""), 0),
        (st("a"), 1),
        (st("é€🙂"), 9),
        (st("Ā"), 2),
        (Expr::List(vec![], s), 0),
        (Expr::List(vec![num(0.), num(1.)], s), 2),
    ] {
        let mut p = eval(2, RAW, RAW);
        p[11] = n;
        result(&p, "", &[], read(&e));
        let mut p = eval(12, raw(read(&e)), RAW);
        let data = input::operand(&mut p, &e, None);
        result(&p, "", data, read(&member(&e, "length")));
    }
    let facts = [
        unknown,
        nonempty,
        make(Interval::top(), SeqFact::Empty),
        point(-2.5),
        make(Interval::from_range(-4., 2.), SeqFact::Unknown),
    ];
    for a in facts {
        for b in facts {
            let env = FactEnv::from([("x".into(), a), ("y".into(), b)]);
            let get = |e: &Expr, scope: &Scope| ch.eval_fact(e, &env, scope);
            let row = |op| eval(op, raw(a), raw(b));
            let mut p = row(4);
            p[11] = 1;
            result(&p, "", &[], get(&x, &blank));
            result(&row(5), "", &[], get(&neg(&x), &blank));
            result(
                &row(11),
                "",
                &[],
                get(
                    &Expr::Ternary(
                        Box::new(Expr::Bool(false, s)),
                        Box::new(x.clone()),
                        Box::new(y.clone()),
                        s,
                    ),
                    &blank,
                ),
            );
            for op in [
                BinOp::Add,
                BinOp::Sub,
                BinOp::Mul,
                BinOp::Div,
                BinOp::Rem,
                BinOp::Eq,
            ] {
                let mut p = row(input::binary(op));
                p[12] = 12;
                result(
                    &p,
                    "",
                    &[],
                    get(
                        &Expr::Binary(op, Box::new(x.clone()), Box::new(y.clone()), s),
                        &blank,
                    ),
                );
            }
            for ty in [Ty::Number, Ty::Bool, Ty::String, Ty::Unit] {
                let xs = scope_with(&blank, "x", ty.clone());
                let ys = scope_with(&blank, "y", ty.clone());
                let mut p = row(6);
                p[12] = input::tag(&ty);
                result(
                    &p,
                    "",
                    &[],
                    get(
                        &Expr::Binary(BinOp::Add, Box::new(x.clone()), Box::new(y.clone()), s),
                        &xs,
                    ),
                );
                p[0] = 3;
                let e = Expr::Template(
                    vec![TemplatePart::Expr(x.clone()), TemplatePart::Expr(y.clone())],
                    s,
                );
                result(&p, "", &[], get(&e, &ys));
            }
        }
        let env = FactEnv::from([("x".into(), a)]);
        for ty in [
            list(0),
            list(3),
            list(u32::MAX),
            Ty::String,
            Ty::List(Box::new(Ty::Number)),
        ] {
            let scope = scope_with(&blank, "x", ty.clone());
            let mut p = eval(12, raw(a), RAW);
            input::operand(&mut p, &x, Some(&ty));
            result(
                &p,
                "",
                &[],
                ch.eval_fact(&member(&x, "length"), &env, &scope),
            );
        }
        for e in [st(""), Expr::Template(vec![], s)] {
            for (l, r) in [(&e, &x), (&x, &e)] {
                let mut p = eval(
                    6,
                    raw(ch.eval_fact(l, &env, &blank)),
                    raw(ch.eval_fact(r, &env, &blank)),
                );
                p[16] = input::form(l) | (input::form(r) << 2);
                result(
                    &p,
                    "",
                    &[],
                    ch.eval_fact(
                        &Expr::Binary(BinOp::Add, Box::new(l.clone()), Box::new(r.clone()), s),
                        &env,
                        &blank,
                    ),
                );
            }
        }
    }
    let env = FactEnv::from([("x".into(), facts[4]), ("y".into(), unknown)]);
    for name in names {
        for args in [
            vec![],
            vec![num(-1.5)],
            vec![Expr::Bool(true, s)],
            vec![x.clone()],
            vec![y.clone()],
            vec![st("🙂")],
            vec![st("")],
            vec![num(3.), num(2.)],
            vec![x.clone(), neg(&x)],
            vec![neg(&x), x.clone()],
            vec![neg(&x), y.clone()],
            vec![st(""), st("a")],
            vec![st(""), st("")],
            vec![x.clone(), y.clone(), num(1.)],
            vec![x.clone(), st(""), y.clone()],
        ] {
            let vals: Vec<_> = args
                .iter()
                .map(|v| raw(ch.eval_fact(v, &env, &blank)))
                .collect();
            let mut p = eval(
                15,
                vals.first().copied().unwrap_or(RAW),
                vals.get(1).copied().unwrap_or(RAW),
            );
            p[11] = args.len() as u32;
            let mut data: &[u8] = &[];
            if let Some(v) = args.first() {
                data = input::operand(&mut p, v, infer(v, &blank, &types.shapes).ok().as_ref());
                if let Some(w) = args.get(1) {
                    p[16] = input::relation(v, w, strip_typed)
                }
            }
            if let Some(f) = ch.fn_summaries.get(name) {
                input::arg(&mut p, raw(f.to_owned()));
                for (t, z) in types.shapes.fns[name].0.iter().zip(vals) {
                    p.push(input::tag(t));
                    input::arg(&mut p, z)
                }
            }
            result(
                &p,
                name,
                data,
                ch.eval_fact(&Expr::Call(name.into(), args.clone(), s), &env, &blank),
            );
        }
    }
    let scope = scope_with(&blank, "x", Ty::Record("R".into()));
    let named = |k: &str, n| Expr::NamedArg(k.into(), Box::new(num(n)), s);
    for fields in [
        vec![],
        vec![named("ref", 1.)],
        vec![
            named("num", 1.),
            num(2.),
            named("ref", 3.),
            named("num", 4.),
            named("length", 5.),
        ],
    ] {
        let obj = Expr::RecordUpdate {
            base: Box::new(x.clone()),
            fields: fields.clone(),
            span: s,
        };
        for key in ["length", "ref", "num", "missing", ""] {
            let t = input::project(&fields, key == "ref", matches!(key, "ref" | "num"));
            let v = ch.eval_fact(&member(&obj, key), &empty, &scope);
            let code = if v == unknown {
                0
            } else if v == make(Interval::from_range(0., f64::MAX), SeqFact::Unknown) {
                1
            } else if v == VarFact::from_kind(&r.kind) {
                2
            } else if v == VarFact::from_ty(&Ty::Number) {
                3
            } else {
                assert_eq!(v, point(v.num.lo));
                3 + v.num.lo as u32
            };
            record("project", &t.p, key, &t.a, "", "", code, &[])
        }
    }
}
