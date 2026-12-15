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
