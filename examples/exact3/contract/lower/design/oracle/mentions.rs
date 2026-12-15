#[test]
fn design_mention_vectors() {
    #[derive(Default)]
    struct Capture(Vec<u32>);
    impl Refusals for Capture {
        fn push(&mut self, e: LowerError) {
            self.0.push(e.span.line);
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
    for rows in [
        vec!["ink = #123456", "paper = ink"],
        vec![
            "ink = color(--brand 1 0 0)",
            "paper = ink",
            "other = rgb(ink)",
        ],
        vec![
            "ink = color(--brand 1 0 0)",
            "x = #000000\n    when tone=dark: ink",
        ],
        vec![
            "label = color(--brand 1 0 0)",
            "a = rgb(-exact-label)",
            "b = rgb(labelx)",
            "c = -exact-label",
        ],
        vec![
            "ink = color(--brand 1 0 0)\n    when tone=dark: rgb(ink)",
            "a = rgb(ink)",
            "b = rgb(ink)",
        ],
    ] {
        let src = format!(
            "forma t\n\naxes\n  tone = day | dark\n\ntheme\n  {}\n",
            rows.join("\n  ")
        );
        let mut design = forma::parse(&src).unwrap();
        let names: Vec<_> = design.tokens.iter().map(|t| t.name.value.clone()).collect();
        let values: Vec<Vec<_>> = design
            .tokens
            .iter()
            .map(|t| {
                std::iter::once(&t.value)
                    .chain(t.whens.iter().map(|w| &w.value))
                    .map(|v| v.value.clone())
                    .collect()
            })
            .collect();
        let mut sink = Capture::default();
        let selected = profiles(&mut sink, &mut design, &Origin::File(0));
        let active: Vec<_> = selected
            .iter()
            .flat_map(|p| {
                [
                    names.iter().position(|n| n == &p.name).unwrap(),
                    values.iter().position(|r| r[0] == p.value).unwrap(),
                ]
            })
            .collect();
        let rejected: Vec<_> = sink
            .0
            .iter()
            .map(|&l| design.tokens.iter().position(|t| t.name.line == l).unwrap())
            .collect();
        println!(
            "DESIGN {}",
            serde_json::json!(["mentions", names, values, active, rejected])
        );
    }
}
