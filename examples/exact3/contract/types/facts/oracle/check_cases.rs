use crate::harvest::{input as io, record, site};
use contract_syntax::{SourceDecl, TypeExpr};
fn raw(f: VarFact) -> io::Fact {
    (f.num.lo, f.num.hi, f.num.not_nan, f.seq as u32)
}
fn diagnostic(p: &[u32], a: &str, b: &str, c: &str, d: &str, err: Option<&TypeError>) {
    let (code, s) = match err {
        None => (0, ""),
        Some(e) => (
            match e.id {
                "type-refinement-type" => 1,
                "type-refinement-violated" => 2,
                "type-refinement-unproved" => 3,
                "type-refinement-untrusted-ingress" => 4,
                _ => panic!("{e:?}"),
            },
            e.message.as_str(),
        ),
    };
    record("verdict", p, a, b, c, d, code, s.as_bytes())
}
pub(crate) fn sample_checks() {
    let mut f = contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap();
    let mut types = Types::default();
    let s = site(13);
    let x = Expr::Ident("x".into(), s);
    let mut sink = Sink::default();
    let sc = Scope::default();
    let t = RefinementTarget::ShapeField {
        shape: "R".into(),
        field: "id".into(),
    };
    let range = Interval::from_range;
    let mut facts = vec![
        VarFact::default(),
        VarFact {
            seq: SeqFact::Empty,
            ..VarFact::default()
        },
        VarFact {
            seq: SeqFact::NonEmpty,
            ..VarFact::default()
        },
    ];
    for num in [
        Interval::finite_any(),
        Interval::point(0.),
        Interval::point(1.),
        Interval::point(2.),
        Interval::point(-1.),
        range(0., 1.),
        range(-1., 0.),
        range(1., 3.),
        range(3., 4.),
        range(-5., -2.),
        Interval::point(f64::INFINITY),
        Interval::point(f64::NEG_INFINITY),
        Interval {
            lo: 3.,
            hi: -1.,
            not_nan: true,
        },
    ] {
        facts.push(VarFact {
            num,
            seq: SeqFact::Unknown,
        })
    }
    let kind = |min, max| RefinementKind::Range { min, max };
    for k in [
        RefinementKind::NonEmpty,
        kind(0., 1.),
        kind(-1., 2.),
        kind(1., 1.),
        kind(-0.05, 1.2e22),
        kind(f64::MIN, f64::MAX),
    ] {
        let r = ScalarRefinement {
            target: t.clone(),
            kind: k,
            span: s,
        };
        let a = r.target.describe();
        let b = describe_kind(&r.kind);
        for ty in [
            Ty::Unit,
            Ty::Number,
            Ty::String,
            Ty::Bool,
            Ty::Option(Box::new(Ty::String)),
            Ty::List(Box::new(Ty::Number)),
            Ty::BoundedList(Box::new(Ty::Bool), 3),
            Ty::Record("R".into()),
            Ty::Unknown,
        ] {
            let p = [0, io::requirement(&r.kind, io::RAW, false)[0], io::tag(&ty)];
            let mut text = String::new();
            let code = if kind_matches_ty(&r.kind, &ty) {
                0
            } else {
                text = format!("`{a}` has type `{ty}`, which does not admit `where {b}`");
                1
            };
            record(
                "verdict",
                &p,
                &a,
                &b,
                &ty.to_string(),
                "",
                code,
                text.as_bytes(),
            );
        }
        for v in &facts {
            let env = FactEnv::from([("x".into(), *v)]);
            for e in [&x, &Expr::Hole(s)] {
                sink.errors.clear();
                let mut ch = Checker {
                    file: &f,
                    types: &types,
                    sink: &mut sink,
                    by_target: Default::default(),
                    fn_summaries: Default::default(),
                };
                ch.verify_expr(e, &r, &env, &sc);
                let p = io::requirement(&r.kind, raw(*v), matches!(e, Expr::Hole(_)));
                diagnostic(&p, &a, &b, &v.num.describe(), "", sink.errors.first());
            }
        }
    }
    for (i, v) in facts.iter().enumerate() {
        let mut p = vec![];
        let mut inputs = vec![];
        for b in [v, &facts[(i + 1) % facts.len()], &facts[5], &facts[3]] {
            for key in [true, false] {
                let mut dst = FactEnv::from([("x".into(), *v)]);
                let refs = inputs.iter().collect::<Vec<_>>();
                join_envs_into(&mut dst, &refs);
                let out = dst.get("x").unwrap().to_owned();
                let mut bytes = vec![];
                let mut code = 0;
                if !refs.is_empty() {
                    bytes.extend(out.num.lo.to_le_bytes());
                    bytes.extend(out.num.hi.to_le_bytes());
                    code = out.num.not_nan as u32 | (out.seq as u32) << 1;
                }
                record("merge", &p, "", "", "", "", code, &bytes);
                let mut next = FactEnv::new();
                if key {
                    next.insert("x".into(), *b);
                }
                io::arg(
                    &mut p,
                    raw(next.get("x").map(|f| f.to_owned()).unwrap_or_default()),
                );
                inputs.push(next);
            }
        }
    }
    // Two fully known, disjoint ranges distinguish joining both
    // arms from taking a minimum. A missing arm widens both to top.
    for (left, right) in [(0., 2.), (3., -2.), (-0., 0.)] {
        let branch = |n| {
            FactEnv::from([(
                "x".into(),
                VarFact {
                    num: Interval::point(n),
                    seq: SeqFact::Unknown,
                },
            )])
        };
        let a = branch(left);
        let b = branch(right);
        let mut dst = branch(8.);
        join_envs_into(&mut dst, &[&a, &b]);
        let v = dst.get("x").unwrap().to_owned();
        let mut p = vec![];
        for f in [&a, &b] {
            io::arg(&mut p, raw(f.get("x").unwrap().to_owned()));
        }
        let mut out = vec![];
        out.extend(v.num.lo.to_le_bytes());
        out.extend(v.num.hi.to_le_bytes());
        record("merge", &p, "", "", "", "", v.num.not_nan as u32, &out);
    }
    let rec = |name: &str| Ty::Record(name.into());
    types.shapes.map.insert(
        "R".into(),
        vec![
            ("id".into(), Ty::Number),
            ("next".into(), Ty::Option(Box::new(rec("S")))),
            ("more".into(), rec("S")),
        ],
    );
    types.shapes.map.insert(
        "S".into(),
        vec![
            ("other".into(), Ty::Number),
            ("loop".into(), rec("R")),
            ("tag".into(), Ty::TaggedEnum("V".into())),
        ],
    );
    types
        .shapes
        .map
        .insert("T".into(), vec![("f".into(), Ty::Number)]);
    types
        .shapes
        .map
        .insert("Free".into(), vec![("label".into(), Ty::String)]);
    types.shapes.tagged_enums.insert(
        "V".into(),
        vec![(
            "Some".into(),
            vec![
                ("list".into(), Ty::List(Box::new(rec("T")))),
                ("self".into(), Ty::TaggedEnum("V".into())),
            ],
        )],
    );
    let rs: Vec<_> = [("R", "id"), ("R", "next"), ("S", "other"), ("T", "f")]
        .iter()
        .map(|&(k, n)| ScalarRefinement {
            target: RefinementTarget::ShapeField {
                shape: k.into(),
                field: n.into(),
            },
            kind: kind(0., 1.),
            span: s,
        })
        .collect();
    let bank: std::collections::BTreeMap<_, _> = rs.iter().map(|r| (r.target.clone(), r)).collect();
    let refs: Vec<_> = bank.values().copied().collect();
    for root in ["R", "S", "T", "V", "Free", "bool"] {
        let shape = TypeExpr::Named(root.into(), s);
        f.sources = vec![SourceDecl {
            name: "wire".into(),
            params: vec![],
            profile: Default::default(),
            shape: shape.clone(),
            lines: vec![],
            span: s,
        }];
        // The real sink retains one error for each (id, span).
        // Peel the first reported target from a fresh bank each time
        // to observe the whole order without changing the sink.
        let mut remaining = bank.clone();
        let ty = types.shapes.resolve(&shape).unwrap();
        let mut bytes = vec![];
        loop {
            sink = Sink::default();
            check_untrusted_ingress(
                &f,
                &types,
                &remaining.clone().into_iter().collect(),
                &mut sink,
            );
            let Some(err) = sink.errors.first() else {
                break;
            };
            let i = refs
                .iter()
                .position(|r| {
                    err.message
                        .contains(&format!("decodes `{}`", r.target.describe()))
                })
                .unwrap();
            assert!(remaining.remove(&refs[i].target).is_some());
            bytes.extend((i as u32).to_le_bytes());
            diagnostic(
                &[3, 0],
                "wire",
                "",
                &refs[i].target.describe(),
                &describe_kind(&refs[i].kind),
                Some(err),
            );
        }
        record(
            "ingress",
            &io::ingress(&types.shapes, &ty, &refs),
            "",
            "",
            "",
            "",
            0,
            &bytes,
        );
    }
    let mut wire=contract_syntax::parse("type R = {\n  id: string }\ncollection items: R key id origin\n  order (id)\ncomponent Items\n  view\n    text \"ok\"\n").unwrap();
    wire.components[0]
        .resources
        .push(contract_syntax::ResourceDecl {
            name: "load".into(),
            source: "api".into(),
            args: vec![],
            identity: None,
            shape: TypeExpr::Named("R".into(), s),
            placeholder: None,
            each: None,
            pages: None,
            transient: false,
            keep: false,
            gate: None,
            span: site(9),
        });
    wire.components[0]
        .mutations
        .push(contract_syntax::MutationDecl {
            name: "post".into(),
            shape: TypeExpr::Named("R".into(), s),
            mode: Default::default(),
            refreshes: vec![],
            then: None,
            span: site(10),
        });
    sink = Sink::default();
    check_untrusted_ingress(
        &wire,
        &types,
        &bank.clone().into_iter().collect(),
        &mut sink,
    );
    for e in &sink.errors {
        let (mode, a, b) = if e.span == site(9) {
            (2, "Items", "load")
        } else if e.span == site(10) {
            (3, "Items", "post")
        } else {
            (1, "items", "")
        };
        let r = refs
            .iter()
            .find(|r| {
                e.message
                    .contains(&format!("decodes `{}`", r.target.describe()))
            })
            .unwrap();
        diagnostic(
            &[3, mode],
            a,
            b,
            &r.target.describe(),
            &describe_kind(&r.kind),
            Some(e),
        )
    }
    let val = |i: u32| Expr::Number(5., site(100 + i));
    let named = |n: &str, i: u32| Expr::NamedArg(n.into(), Box::new(val(i)), site(200 + i));
    let mut ch = Checker {
        file: &f,
        types: &types,
        sink: &mut sink,
        by_target: bank.into_iter().collect(),
        fn_summaries: Default::default(),
    };
    for args in [
        vec![],
        vec![val(0)],
        vec![val(0), val(1), val(2), val(3)],
        vec![val(0), named("id", 1), named("bad", 2)],
        vec![named("next", 0), named("id", 1)],
    ] {
        let e = Expr::Call("R".into(), args.clone(), s);
        *ch.sink = Sink::default();
        ch.check_expr(&e, &FactEnv::default(), &sc, None);
        let mut rows = vec![];
        let mut out = vec![];
        for (i, v) in args.iter().enumerate() {
            let k = match v {
                Expr::NamedArg(k, ..) => Some(k.as_str()),
                _ => None,
            };
            let token = |k: Option<&str>| match k {
                Some("id") => 1,
                Some("next") => 2,
                _ => 0,
            };
            rows.push([
                k.is_some() as u32,
                token(k),
                token(["id", "next"].get(i).copied()),
                0,
                0,
            ]);
            if let Some(e) = ch
                .sink
                .errors
                .iter()
                .find(|e| e.span == site(100 + i as u32))
            {
                out.extend((2 * i as u32 + k.is_some() as u32).to_le_bytes());
                out.extend((e.message.contains(&rs[1].target.describe()) as u32).to_le_bytes());
            }
        }
        record(
            "targets",
            &io::target_packet(0, true, false, true, &rows),
            "",
            "",
            "",
            "",
            0,
            &out,
        )
    }
    *ch.sink = Sink::default();
    ch.check_expr(
        &Expr::RecordUpdate {
            base: Box::new(x.clone()),
            fields: vec![],
            span: s,
        },
        &FactEnv::new(),
        &sc,
        None,
    );
    record(
        "targets",
        &[1, 0, 0, 1],
        "",
        "",
        "",
        "",
        3,
        ch.sink.errors[0].message.as_bytes(),
    );
    // The branch join and the distinction between a propagated state
    // and a shadowing local are visible without private AST probes.
    for ty in [Ty::Number, Ty::String, Ty::Bool] {
        let mut e = FactEnv::from([("x".into(), VarFact::from_ty(&ty))]);
        let op = Stmt::Assign {
            target: "x".into(),
            expr: val(0),
            span: s,
        };
        ch.check_stmts(
            &[op],
            &mut e,
            &sc,
            &f.components[0],
            &crate::ComponentTypes::default(),
            &Default::default(),
        );
        assert_eq!(e.get("x").unwrap().to_owned().num, Interval::point(5.));
        record("flow", &[2, 1, 0], "", "", "", "", 0, b"ESWD");
    }
}

// Private request traces. Tags 8 and 9 close a call and a record
// update. The first child is shared syntax in the parent scope.
// For a conditional or a match the other children are separate arms.
pub(crate) fn visit_protocol() {
    let trace = |rows: &[u32], commands: &[[u32; 3]]| {
        let bytes: Vec<_> = commands
            .iter()
            .flatten()
            .flat_map(|word| word.to_le_bytes())
            .collect();
        record("visit", rows, "", "", "", "", 0, &bytes)
    };
    trace(&[], &[]);
    trace(&[0, 1], &[]);
    trace(
        &[8, 4, 9, 3, 8, 3, 8, 4],
        &[[10, 2, 0], [11, 1, 0], [10, 3, 0], [10, 0, 0]],
    );
    trace(
        &[1, 4, 8, 2, 8, 3, 9, 4],
        &[
            [10, 1, 0],
            [1, 0, 1],
            [10, 2, 0],
            [8, 0, 1],
            [2, 0, 2],
            [11, 3, 0],
            [8, 0, 2],
        ],
    );
    trace(
        &[2, 3, 8, 2, 8, 3],
        &[[10, 1, 0], [3, 0, 1], [10, 2, 0], [8, 0, 1]],
    );
    trace(
        &[3, 4, 0, 2, 8, 3, 8, 4],
        &[[4, 0, 1], [10, 2, 0], [8, 0, 1], [10, 3, 0]],
    );
    trace(
        &[4, 4, 8, 2, 0, 3, 8, 4],
        &[
            [10, 1, 0],
            [5, 0, 1],
            [8, 0, 1],
            [5, 0, 2],
            [10, 3, 0],
            [8, 0, 2],
        ],
    );
    trace(
        &[5, 3, 5, 3, 8, 3],
        &[[6, 0, 0], [6, 1, 0], [10, 2, 0], [8, 1, 0], [8, 0, 0]],
    );
    trace(
        &[6, 4, 8, 2, 8, 3, 0, 4],
        &[[10, 1, 0], [10, 2, 0], [7, 0, 2], [8, 0, 2]],
    );
    trace(
        &[7, 6, 8, 3, 0, 3, 0, 4, 0, 6, 9, 6],
        &[[10, 1, 0], [9, 0, 0], [9, 0, 1], [11, 5, 0]],
    );
}
