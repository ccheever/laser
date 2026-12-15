#[test]
fn design_condition_vectors() {
    #[derive(Default)]
    struct Capture(Vec<LowerError>);
    impl Refusals for Capture {
        fn push(&mut self, e: LowerError) {
            self.0.push(e);
        }
        fn span(&self, _: &Origin, l: u32, c: u32) -> Span {
            Span::point(l, c)
        }
    }
    let _scope = exact_kernel_style::style::profiled::declarations([(
        "--brand",
        "assets/brand.icc",
        "perceptual",
    )]);
    let names = ["tone", "day", "dark", "other"];
    for cases in [
        vec![],
        vec![vec![0, 1]],
        vec![vec![0, 2]],
        vec![vec![3, 1]],
        vec![vec![]],
        vec![vec![0, 2], vec![0, 1], vec![0, 1]],
        vec![vec![0, 1, 3, 1]],
        vec![vec![0, 1, 0, 1]],
    ] {
        let mut d=forma::parse("forma t\n\naxes\n  tone = day | dark\n\ntheme\n  ink = color(--brand 1 0 0)\n    when tone=dark: #000000\n  x = rgb(ink)\n").unwrap();
        let w = d.tokens[0].whens.pop().unwrap();
        for (i, pairs) in cases.iter().enumerate() {
            let mut w = w.clone();
            w.line = 100 + i as u32;
            w.conds = pairs
                .chunks_exact(2)
                .map(|p| (names[p[0]].to_owned(), names[p[1]].to_owned()))
                .collect();
            d.tokens[0].whens.push(w);
        }
        let mut sink = Capture::default();
        profiles(&mut sink, &mut d, &Origin::File(0));
        let mention = sink.0.pop().unwrap();
        assert_eq!(mention.span.line, d.tokens[1].name.line);
        let (hit, message) = sink
            .0
            .pop()
            .map_or((0, String::new()), |e| (e.span.line - 99, e.message));
        assert!(sink.0.is_empty());
        println!(
            "DESIGN {}",
            serde_json::json!(["condition", cases, hit, message, mention.message])
        );
    }
}
