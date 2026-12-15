#[test]
fn design_binder_vectors() {
    #[derive(Default)]
    struct Capture(LowerCx, Vec<&'static str>);
    impl Refusals for Capture {
        fn push(&mut self, e: LowerError) {
            self.1.push(e.id);
        }
        fn span(&self, _: &Origin, line: u32, col: u32) -> Span {
            Span::point(line, col)
        }
    }
    impl Sink for Capture {
        fn said(&self, _: Span, _: &str) -> bool {
            false
        }
        fn plan(&mut self, _: &[ThemeEntry], _: &forma::Folding) {}
        fn stacks(&mut self, entries: &[ThemeEntry]) -> Vec<String> {
            entries.iter().map(|e| e.value.clone()).collect()
        }
        fn cx(&mut self) -> &mut LowerCx {
            &mut self.0
        }
    }
    use forma::{Kind, Value};
    for role in [false, true] {
        for profile in [None, Some("2"), Some("4")] {
            for tuple in [
                vec![],
                vec![0],
                vec![1],
                vec![1, 0],
                vec![0, 1],
                vec![0, 0],
                vec![1, 1],
                vec![1, 2, 1],
                vec![1, 2, 2, 3, 1],
            ] {
                let d = forma::parse("forma t\n\ntheme\n  amount = #123456\n").unwrap();
                let mut f = forma::check_design(d, vocab_ref()).unwrap();
                let name = if role { "label" } else { "amount" };
                f.design.tokens[0].name.value = name.into();
                let t = &mut f.tokens[0];
                t.kind = Kind::Number;
                t.values = tuple
                    .iter()
                    .map(|&n| {
                        if n == 0 {
                            Value::Inherited(Kind::Number)
                        } else {
                            Value::Number(n as f64)
                        }
                    })
                    .collect();
                let flags: Vec<_> = t
                    .values
                    .iter()
                    .map(|v| u8::from(matches!(v, Value::Inherited(_))))
                    .collect();
                let css: Vec<_> = t.values.iter().map(Value::css).collect();
                let (ids, replacement, strings) = design_packet::css_ids(&css, profile);
                let profiled: Vec<_> = profile
                    .into_iter()
                    .map(|v| Profiled {
                        name: name.to_string(),
                        value: v.to_string(),
                    })
                    .collect();
                let mut sink = Capture::default();
                let (entries, _scope) = bind(&mut sink, &f, &[], &profiled, &Origin::File(1));
                let code = match sink.1.as_slice() {
                    ["forma.inherit-computed"] => 1,
                    ["forma-role-axis"] => 2,
                    [] if entries.is_empty() => 0,
                    [] => {
                        4 + 8 * u32::from(entries[0].inherited)
                            + 16 * u32::from(!entries[0].slices.is_empty())
                    }
                    other => panic!("{other:?}"),
                };
                let key = |s: &String| strings.iter().position(|t| t == s).unwrap();
                let values: Vec<_> = entries
                    .first()
                    .map(|e| {
                        if e.slices.is_empty() {
                            vec![key(&e.value); tuple.len()]
                        } else {
                            e.slices.iter().map(key).collect()
                        }
                    })
                    .unwrap_or_default();
                let distinct: Vec<_> = sink
                    .0
                    .measures
                    .first()
                    .map(|m| m.2.iter().map(key).collect())
                    .unwrap_or_default();
                println!(
                    "DESIGN {}",
                    serde_json::json!([
                        "bind",
                        ids,
                        flags,
                        replacement,
                        role,
                        code,
                        values,
                        distinct
                    ])
                );
            }
        }
    }
}

#[test]
fn design_profile_vectors() {
    let _scope = exact_kernel_style::style::profiled::declarations([(
        "--brand",
        "assets/brand.icc",
        "perceptual",
    )]);
    struct Capture;
    impl Refusals for Capture {
        fn push(&mut self, _: LowerError) {}
        fn span(&self, _: &Origin, line: u32, col: u32) -> Span {
            Span::point(line, col)
        }
    }
    for items in [
        vec!["#123456"],
        vec![
            "color(--brand 0.1 0.2 0.3 0.4)",
            "color(--brand 0.2 0.2 0.3 0.4)",
        ],
        vec!["color(--brand 0.1 0.2 0.3 0.4)", "t0", "t1", "t0"],
        vec![
            "t2",
            "t0",
            "color(--brand 0.1 0.2 0.3 0.4)",
            "color(--brand 0.2 0.2 0.3 0.4)",
        ],
        vec!["t1", "t0", "color(--broken)"],
        vec![
            "color(--brand 0.1 0.2 0.3 0.4)",
            "t0",
            "t0",
            "t0",
            "t0",
            "t0",
            "t0",
        ],
        vec![
            "color(--brand 0.1 0.2 0.3 0.4)",
            "t0\n    when density=compact: #444444",
            "t1",
        ],
    ] {
        let mut text = String::from("forma t\n\naxes\n  density = regular | compact\n\ntheme\n");
        for (i, s) in items.iter().enumerate() {
            text.push_str(&format!("  t{i} = {s}\n"));
        }
        let mut design = forma::parse(&text).unwrap();
        if items.len() == 2 {
            design.tokens[0].name.value = "label".into();
            design.tokens[1].name.value = "-exact-label".into();
        }
        let (keys, rows, bytes) = design_packet::profile_rows(&design);
        let names: Vec<_> = design.tokens.iter().map(|t| t.name.value.clone()).collect();
        let values: Vec<_> = design
            .tokens
            .iter()
            .map(|t| t.value.value.trim().to_string())
            .collect();
        let profiles = profiles(&mut Capture, &mut design, &Origin::File(1));
        let out: Vec<_> = profiles
            .iter()
            .map(|p| {
                [
                    names.iter().position(|n| n == &p.name).unwrap(),
                    values.iter().position(|v| v == &p.value).unwrap(),
                ]
            })
            .collect();
        println!(
            "DESIGN {}",
            serde_json::json!(["profiles", keys, rows, bytes, out])
        );
    }
}
