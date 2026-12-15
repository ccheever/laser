#[test]
fn design_scan_vectors() {
    let mut examples = vec![
        "",
        "rgb(ink)",
        "RGB(ink)",
        "outer(rgb(ink),red)",
        "light-dark(#fff,rgb(ink))",
        "foo.bar.rgb(ink)",
        "rgb(red) rgb(ink)",
        "rgb(ink)rgb(ink)",
        "rgb(ink",
        "q(rgb(ink)",
        "rgb(ink))",
        "rgb(é.ink)",
        "🎨rgb(ink)",
        "rgb() ink",
        "ink(rgb(red))",
        "xxrgb(ink)",
        "rgb(ink2)",
        "rgb(.ink)",
        "color-mix(in srgb, ink 30%, white)",
        "none(ink) rgba(ink, .3)",
    ];
    let colours: Vec<_> = COLOUR_FNS
        .iter()
        .map(|name| format!("{name}(ink)"))
        .collect();
    examples.extend(colours.iter().map(String::as_str));
    for text in examples {
        let hits: Vec<_> = words(text)
            .filter(|w| *w == "ink")
            .map(|w| w.as_ptr() as usize - text.as_ptr() as usize)
            .collect();
        let result = std::panic::catch_unwind(|| expressions(text, &|w| w == "ink"));
        if text == "🎨rgb(ink)" {
            let panic = result.unwrap_err();
            let message = panic
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied())
                .unwrap();
            assert!(message.contains("not a char boundary"), "{message}");
            println!("DESIGN {}", serde_json::json!(["expr", text, hits, null]));
            continue;
        }
        let ranges: Vec<_> = result
            .unwrap()
            .into_iter()
            .map(|w| [w.as_ptr() as usize - text.as_ptr() as usize, w.len()])
            .collect();
        println!("DESIGN {}", serde_json::json!(["expr", text, hits, ranges]));
    }
    let d = exact_forma::parse("forma t\n\ntheme\n  ink = #123456\n").unwrap();
    for mask in 0..16 {
        let literals: Vec<_> = ["rgb(ink)", "hsl(ink)", "rgb(ink)", "rgb(ink)"]
            .iter()
            .enumerate()
            .map(|(i, s)| {
                (
                    s.to_string(),
                    Span::point(i as u32, 1),
                    mask & (1 << i) != 0,
                )
            })
            .collect();
        let strict: Vec<_> = literals.iter().map(|t| t.2 as u8).collect();
        let read = Read {
            literals,
            computed: false,
            computed_measure: false,
            folded: Default::default(),
            rows: vec![],
            left: Default::default(),
        };
        let result: Vec<_> = read
            .bind(&d)
            .synthetic
            .iter()
            .map(|s| s.span.line)
            .collect();
        println!(
            "DESIGN {}",
            serde_json::json!(["selected", [0, 1, 0, 0], strict, result])
        );
    }
}
