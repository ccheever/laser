#[test]
fn design_reads() {
    for (names, lines) in [
        (vec![], vec![]),
        (vec![], vec![("x x x", true), ("", false)]),
        (
            vec!["ink"],
            vec![
                ("rgb(ink)", false),
                ("light-dark(ink,blue)", true),
                ("rgb(ink)", true),
                ("rgb(ink)", true),
            ],
        ),
        (
            vec!["label", "label"],
            vec![
                ("rgb(-exact-label) hsl(label)", true),
                ("rgb(LABEL)", false),
            ],
        ),
        (
            vec!["é", "ink.hot"],
            vec![("rgb(ink) rgb(ink.hot)", true), ("rgb(ink.hot)", false)],
        ),
        (
            vec!["a"],
            vec![(" rgb(a)rgb(a)hsl(a)", false), ("hsl(a)", true)],
        ),
        (
            vec!["x"],
            vec![("z a Z z _ y b x w t u v", true), ("a(x)", false)],
        ),
        (
            vec!["ink"],
            vec![("foo(rgb(ink)) rgb(ink", true), ("none((ink)", false)],
        ),
    ] {
        let mut design = exact_forma::Design::default();
        for n in &names {
            let mut t = exact_forma::parse("forma t\n\ntheme\n  a = #123456\n")
                .unwrap()
                .tokens
                .remove(0);
            t.name.value = n.to_string();
            design.tokens.push(t);
        }
        let read = Read {
            literals: lines
                .iter()
                .enumerate()
                .map(|(i, (s, b))| (s.to_string(), Span::point(i as u32, 1), *b))
                .collect(),
            computed: false,
            computed_measure: true,
            folded: Default::default(),
            rows: vec![],
            left: Default::default(),
        };
        let said = read.bind(&design);
        assert!(!said.computed && said.computed_measure);
        let chosen: Vec<_> = said
            .synthetic
            .iter()
            .map(|s| (&s.expr, s.span.line, s.strict))
            .collect();
        println!(
            "DESIGN {}",
            serde_json::json!(["read", names, lines, said.words, chosen])
        );
    }
}
