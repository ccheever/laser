fn main() {
    SKIP.set(String::new()).unwrap();
    let mut r = Stream(0x2860_2026_1215_1ace);
    let names = [
        "",
        "a",
        "b",
        "a#foo",
        "a#",
        "a#foo.",
        "foo",
        "foo.",
        "#",
        "#.",
        ".x",
        "a#C.x",
        "C.x",
        "a#C",
        "b#C",
        "b#C.x",
        "é#C.x",
        "a.b#C.x",
        "#C",
        "#C.x",
        "a#C..",
        "C..",
        "a#C.#.x",
        "a#b#foo",
        "a#b#C.x",
        "a#C.é",
        "a#x.y.z",
        ".",
        "..",
        "a#.",
        "z#🦀.é",
    ];
    let values = [
        "",
        "p",
        "pa",
        "par",
        "param",
        "param.",
        "param.fo",
        "param.foo",
        "param.é",
        "a#foo",
        "C.x",
    ];
    for _ in 0..20000 {
        let ps: Vec<_> = (0..r.next() % 9)
            .map(|i| {
                let mut p = token("a#C", &format!("p{i}"));
                p.full = r.pick(&names).into();
                p.token = r.pick(&values).into();
                p
            })
            .collect();
        let ids: Vec<String> = (0..r.next() % 4)
            .map(|_| r.pick(&names).to_string())
            .collect();
        let got = names::Resolver::new(&ps, &ids);
        let want = params::Resolver::new(&ps, &ids);
        for q in names.iter().chain(values.iter()) {
            let outcome = |r: Result<&params::ParamToken, LowerError>| {
                r.map(|p| p.param.name.clone())
                    .map_err(|e| (e.id, e.message))
            };
            let items = || ps.iter().map(|p| (&p.full, &p.token)).collect::<Vec<_>>();
            assert_eq!(
                outcome(got.resolve(q)),
                outcome(want.resolve(q)),
                "{:?} {ids:?} {q:?}",
                items()
            );
            assert_eq!(
                got.names_a_param(q),
                want.names_a_param(q),
                "{:?} {ids:?} {q:?}",
                items()
            );
        }
        if ps.iter().all(|p| !p.token.is_empty()) {
            let msg = "éparam.éparam.foo param.🦀.param.";
            let expected = params::shown(msg, &ps);
            assert_eq!(names::shown(msg, &ps), expected);
            assert_eq!(names::Shown::new(&ps).text(msg), expected);
        }
    }
    println!("20000 sets x {} queries passed", names.len() + values.len());
    scale_and_depth();
    visitors::compare();
    {
        let ids = vec!["app.contract#Tile".to_string()];
        let vocab = exact_forma::Vocab::default();
        let project = |v: Vec<(u32, u32, LowerError)>| {
            v.into_iter()
                .map(|(l, c, e)| (l, c, e.id, e.message, e.span))
                .collect::<Vec<_>>()
        };
        let words = [
            "0px",
            "8px",
            "10px",
            "12em",
            "Tile.gap",
            "ref.x",
            "missing.value",
            "24px",
        ];
        let mut findings = 0;
        for n in 0..1000 {
            let ps: Vec<_> = ["gap", "pad", "extra"]
                .iter()
                .map(|name| {
                    let mut t = token(&ids[0], name);
                    if r.next() % 5 != 0 {
                        t.param.attrs.push(ParamAttr {
                            name: "range".into(),
                            value: ParamValue::Str(r.pick(&["0..8", "1..9", "bad"]).into()),
                            span: Span::default(),
                        });
                    }
                    t
                })
                .collect();
            let text = format!(
                "forma app\ntheme\n  ref.x = ref.y\n  ref.y = {}\nparams\n  Tile.gap = {}\n  Tile.pad = {}\n  Tile.extra = {}\n",
                r.pick(&words),
                r.pick(&words),
                r.pick(&words),
                r.pick(&words)
            );
            let mut d = exact_forma::parse(&text).unwrap();
            for line in &mut d.params {
                for i in 0..r.next() % 3 {
                    let mut value = line.value.clone();
                    value.line += 11;
                    value.col += i as u32;
                    value.value = r.pick(&words).into();
                    line.whens.push(exact_forma::When {
                        conds: vec![],
                        line: value.line,
                        col: value.col,
                        value,
                    });
                }
            }
            let file = [None, Some("app.contract"), Some("other")][n % 3];
            let want = project(params::written_ranges(&d, &ps, &ids, &vocab, file));
            findings += want.len();
            assert_eq!(
                project(names::written_ranges(&d, &ps, &ids, &vocab, file)),
                want,
                "{n} {text}"
            );
        }
        assert!(findings > 0);
        println!("1000 written designs passed with {findings} diagnostics");
        let mut counts = (0, 0);
        for n in 0..1000 {
            let value = r.pick(&[
                "param.pad",
                "param.missing",
                "11px",
                "calc(param.pad + param.bad)",
                "param.gap",
            ]);
            let meta = r.pick(&[
                "step=1",
                "range=2..5",
                "group=Shape",
                "bad=foo",
                "step=1  group=Shape",
            ]);
            let range = r.pick(&["", "in 0..8  "]);
            let d = contract_syntax::DesignSource {
                path: "card.forma".into(),
                home: format!("kit/{n}.forma"),
                source_id: n,
                bindable: false,
                package: (n % 2 == 0).then(|| "@scope/kit".into()),
                root: (n % 3 == 0).then(|| "example".into()),
                text: format!(
                    "forma app\ncomponent Card\n  params\n    pad: length = {n}px  {range}{meta}\n    gap: length = {value}\n"
                ),
            };
            let (want, expected) = params::design_tokens(&d);
            counts.0 += want.len();
            counts.1 += expected.len();
            let (got, actual) = names::design_tokens(&d);
            assert_eq!(got, want, "{}", d.text);
            assert_eq!(errors(actual), errors(expected), "{}", d.text);
        }
        assert!(counts.0 > 0 && counts.1 > 0);
        println!(
            "1000 metadata designs passed with {} tokens and {} diagnostics",
            counts.0, counts.1
        );
    }
}

fn scale_and_depth() {
    let grammar = [
        "radius.sm",
        "radius.lg",
        "radius.full",
        "space.sm",
        "space.md",
        "space.xs",
        "space.xl",
        "🦀",
        "é",
        "calc(",
        "min(",
        "max(",
        "ClAmP(",
        "MIN(",
        "CaLc(",
        "clamp(",
        "calcX(",
        "--",
        "var(--",
        "0px",
        "1",
        "*",
        " ",
        "  ",
        "\u{3000}",
        "\u{a0}",
        "(",
        ")",
        ",",
        "))",
        ", ",
        "_",
        "X",
        "foo(",
        "#",
        "-",
        ".",
        "\t",
        "\u{85}",
        "\0",
    ];
    let mut r = Stream(0x7168_12da_9f13_3807);
    for round in 0..100_000 {
        let mut s = String::new();
        for _ in 0..r.next() % 32 {
            s.push_str(r.pick(&grammar));
        }
        // Bits 5 through 9 pass s through unchanged and rotate the five columns.
        scaling::compare(&s, "ink", f32::from_bits(5 + round % 5));
    }
    println!("100000 extra scale inputs passed");
    for n in [1_000, 100_000] {
        for s in [
            "space.sm,".repeat(n),
            format!("{}space.xl{}", "(".repeat(n), ")".repeat(n)),
            format!("calc({}radius.sm{}", "(".repeat(n), ")".repeat(n)),
        ] {
            scaling::compare(&s, "ink", f32::from_bits(6));
        }
        word::compare(&"param.fill ".repeat(n), (false, false), None);
        timing::compare(
            &"duration.fast ".repeat(n),
            (false, false),
            None,
            "transition",
            &[("duration.fast".into(), "1s".into())],
        );
    }
    println!("10 depth and length cases passed");
}

mod visitors {
    use super::{Stream, cl_ffi, live};
    use contract_lower::params::PREFIX;
    use contract_syntax::{Attr, BinOp, Expr, Node, Span, TemplatePart};
    type Event = (String, (bool, bool), Option<char>, Span, bool, bool);
    mod tags {
        pub fn style(name: &str) -> bool {
            name == "color"
        }
    }
    mod before {
        include!("before.rs");
    }
    mod after {
        include!("after.rs");
    }

    fn expression(r: &mut Stream, depth: usize, spans: &[Span]) -> Expr {
        let s = spans[r.next() % spans.len()];
        let mut word = || {
            r.pick(&[
                "é",
                "VaR(--a)",
                "param.a",
                "ease.in param.a ",
                "' ",
                "symbol:var(--b)",
                "💡",
                "var(",
                "",
            ])
            .to_owned()
        };
        let name = word();
        if depth == 0 {
            return Expr::Str(name, s);
        }
        let child = |r: &mut Stream| Box::new(expression(r, depth - 1, spans));
        match r.next() % 9 {
            0 => Expr::Let {
                name,
                value: child(r),
                body: child(r),
                span: s,
            },
            1 => Expr::Binary(BinOp::Add, child(r), child(r), s),
            2 => Expr::Binary(BinOp::Eq, child(r), child(r), s),
            3 => Expr::Ternary(child(r), child(r), child(r), s),
            4 => Expr::List(vec![*child(r), *child(r)], s),
            5 => Expr::Some(child(r), s),
            6 => Expr::None(s),
            _ => Expr::Template(
                vec![
                    TemplatePart::Text(name),
                    TemplatePart::Expr(*child(r)),
                    TemplatePart::Expr(*child(r)),
                    TemplatePart::Text("' var(--a)".into()),
                ],
                s,
            ),
        }
    }
    pub fn compare() {
        let mut r = Stream(0x234d_ef71_b193_7dad);
        let spans = [
            Span::at(0, 2, 3, 4),
            Span::at(1, 2, 3, 4),
            Span::at(0, 2, 3, 5),
            Span::at(0, 2, 4, 5),
            Span::at(0, 3, 4, 5),
        ];
        let mut selected = 0;
        let mut sites = 0;
        for _ in 0..2500 {
            let own: Vec<_> = (0..r.next() % 7)
                .map(|_| spans[r.next() % spans.len()])
                .collect();
            let mut attrs = vec![];
            for _ in 0..4 {
                let e = expression(&mut r, 4, &spans);
                let value = r.next() % 2 == 0;
                assert_eq!(
                    before::trace(e.clone(), value),
                    after::trace(e.clone(), value),
                    "{e:?}"
                );
                let motion = before::sites(e.clone());
                sites += motion.1.len();
                assert_eq!(motion, after::sites(e.clone()), "{e:?}");
                attrs.push(Attr {
                    name: r.pick(&["color", "text"]).into(),
                    span: e.span(),
                    value: e,
                    written: true,
                });
            }
            let element = |attrs, children| Node::Element {
                attrs,
                children,
                tag: "box".into(),
                positional: vec![],
                span: spans[0],
                instance: 0,
            };
            let child = element(attrs.split_off(2), vec![]);
            let view = [element(attrs, vec![child])];
            let want = before::selected(&view, &own);
            selected += want.len();
            assert_eq!(want, after::selected(&view, &own));
        }
        assert!(selected > 0 && sites > 0);
        println!("10000 motion expressions passed, {sites} ordered sites");
        designs(&mut r);
        println!(
            "10000 expression edits and 2500 carried views passed, {selected} selected attributes"
        );
    }

    fn designs(r: &mut Stream) {
        use exact_forma::{At, Axis, Design, Dial, DialKind, Token, When};
        let at = |value: String, line| At {
            value,
            line,
            col: 3,
        };
        for _ in 0..5000 {
            let mut d = Design::default();
            for i in 1..=1 + r.next() % 15 {
                let n = r.next() % 12;
                let name = at(
                    format!("exact.probe{n}{}", r.pick(&["", ".dial3", "3", "é"])),
                    i as u32,
                );
                let value = at("1".into(), i as u32);
                let ty = r.next() % 5;
                if ty == 0 {
                    d.axes.push(Axis {
                        name,
                        values: vec!["dark".into()],
                        under_dark: false,
                    });
                } else if ty == 1 {
                    d.dials.push(Dial {
                        name,
                        value,
                        kind: DialKind::Number,
                        range: None,
                        meta: vec![],
                    });
                } else {
                    let row = Token {
                        name,
                        value,
                        kind: None,
                        whens: vec![When {
                            conds: vec![],
                            value: at("0".into(), 31),
                            line: 31,
                            col: 1,
                        }],
                        meta: vec![],
                    };
                    match ty {
                        2 => d.tokens.push(row),
                        3 => d.icons.push(row),
                        _ => d.params.push(row),
                    }
                }
            }
            let v = at("12".into(), 40);
            let w = at("24".into(), 41);
            let changes: Vec<_> = if d.params.is_empty() {
                vec![]
            } else {
                (0..r.next() % 9)
                    .map(|i| (r.next() % d.params.len(), if i % 2 == 0 { &v } else { &w }))
                    .collect()
            };
            assert_eq!(before::build(&d, &changes), after::build(&d, &changes));
        }
        println!("5000 materialized override probes passed before Forma layout");
    }
}
