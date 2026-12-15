use super::*;
use contract_syntax::UnOp;
fn list(t: Ty) -> Ty {
    Ty::List(Box::new(t))
}
fn shapes() -> Shapes {
    let mut s = Shapes::default();
    s.map.insert(
        "T".into(),
        vec![
            ("beats".into(), Ty::Number),
            ("loops".into(), Ty::Number),
            ("offset".into(), Ty::Number),
            ("output".into(), Ty::String),
            ("steps".into(), list(Ty::Record("S".into()))),
        ],
    );
    s.map.insert(
        "S".into(),
        [
            "beat",
            "src",
            "gain",
            "group",
            "note",
            "velocity",
            "channel",
            "duration",
            "haptic",
            "playbackRate",
            "pan",
        ]
        .into_iter()
        .enumerate()
        .map(|(i, key)| {
            (
                key.into(),
                if [1, 3, 8].contains(&i) {
                    Ty::String
                } else {
                    Ty::Number
                },
            )
        })
        .collect(),
    );
    s
}
fn exercise(
    c: &mut Component,
    s: &Shapes,
    tracks: Ty,
    opts: Vec<(&str, Ty)>,
    literal: Option<Expr>,
) {
    let mut q = seq(Expr::Ident("tracks".into(), site(1)), 1);
    let mut sc = Scope::default();
    let mut names = vec![("tracks".into(), Ref::Slot(0), tracks)];
    for (i, (name, t)) in opts.into_iter().enumerate() {
        let k = i as u32 + 1;
        let key = format!("v{k}");
        let e = literal
            .clone()
            .unwrap_or_else(|| Expr::Ident(key.clone(), site(2 * k + 1)));
        names.push((key, Ref::Slot(k), t));
        q.options.push((name.into(), e, site(2 * k + 2)))
    }
    sc.push(names);
    c.sequences = vec![q];
    let mut sink = Sink::default();
    tasks::sequences::check(c, true, &sc, s, &mut sink);
    let q = &c.sequences[0];
    let mut input = input::Tape::seq(q, s);
    for (i, e) in std::iter::once(&q.tracks)
        .chain(q.options.iter().map(|v| &v.1))
        .enumerate()
    {
        input.reply(i, &crate::infer(e, &sc, s).unwrap())
    }
    assert!(sink.errors.len() <= 1);
    let (code, msg) = sink.errors.first().map_or((0, ""), |e| {
        assert_eq!(e.id, "type-sequence-play");
        let r = (1..=2 * input.p[0]).find(|&j| site(j) == e.span).unwrap();
        (r, e.message.as_str())
    });
    record("play", &input.p, &input.a, "", "", "", code, msg.as_bytes());
}
pub fn run() {
    let mut c = app();
    let sh = shapes();
    let good = || list(Ty::Record("T".into()));
    let clock = || vec![("clock", Ty::String)];
    let empty = || list(Ty::Unknown);
    for t in types() {
        for t in [
            t.clone(),
            list(t.clone()),
            Ty::BoundedList(Box::new(t.clone()), 2),
        ] {
            exercise(&mut c, &sh, t.clone(), clock(), None);
            exercise(
                &mut c,
                &sh,
                empty(),
                vec![("countIn", t), ("bpm", Ty::Number)],
                None,
            )
        }
    }
    for t in types() {
        for n in [
            "bpm", "from", "clock", "clockOut", "countIn", "α", "ended", "",
        ] {
            exercise(&mut c, &sh, good(), vec![(n, t.clone())], None);
        }
    }
    for ty in [
        good(),
        empty(),
        Ty::BoundedList(Box::new(Ty::Record("T".into())), 1),
    ] {
        for opts in [
            vec![],
            clock(),
            vec![
                ("bpm", Ty::Number),
                ("from", Ty::Number),
                ("countIn", list(Ty::Record("S".into()))),
                ("clock", Ty::String),
                ("clockOut", Ty::String),
            ],
            vec![("clock", Ty::String), ("clock", Ty::Number)],
            vec![
                ("from", Ty::Number),
                ("bpm", Ty::Number),
                ("from", Ty::String),
            ],
            vec![
                (
                    "countIn",
                    Ty::BoundedList(Box::new(Ty::Record("S".into())), 1),
                ),
                ("clock", Ty::String),
            ],
        ] {
            exercise(&mut c, &sh, ty.clone(), opts, None)
        }
    }
    for value in [
        0.,
        -0.,
        1.,
        -1.,
        0.1,
        -0.123,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        -f64::NAN,
        -f64::MAX,
        -f64::from_bits(1),
    ] {
        let mut x = Expr::Number(value, site(3));
        for _ in 0..3 {
            for opt in ["bpm", "from"] {
                exercise(
                    &mut c,
                    &sh,
                    empty(),
                    vec![(opt, Ty::Number)],
                    Some(x.clone()),
                )
            }
            x = Expr::Unary(UnOp::Neg, Box::new(x), site(3))
        }
    }
    for name in ["S", "T"] {
        let mut s = shapes();
        s.map.remove(name);
        exercise(&mut c, &s, good(), clock(), None);
        let count = sh.map[name].len();
        for n in 0..=count + 1 {
            let mut s = shapes();
            s.map
                .get_mut(name)
                .unwrap()
                .resize(n, ("other".into(), Ty::Number));
            exercise(&mut c, &s, good(), clock(), None)
        }
        for i in 0..count {
            for replace in [
                None,
                Some(Ty::Bool),
                Some(Ty::Unknown),
                Some(list(Ty::Number)),
                Some(Ty::BoundedList(Box::new(Ty::Record("S".into())), 1)),
            ] {
                let mut s = shapes();
                let f = &mut s.map.get_mut(name).unwrap()[i];
                if let Some(t) = replace {
                    f.1 = t
                } else {
                    f.0 = "other".into()
                }
                exercise(&mut c, &s, good(), clock(), None)
            }
        }
    }
}
