#[test]
fn design_private_vectors() {
    let fixture = include_str!("../tests/llp1245_regressions.rs");
    let mut texts: Vec<&str> = fixture
        .lines()
        .filter(|s| s.contains("ui.") || s.contains("var(--") || s.contains("space."))
        .map(str::trim)
        .collect();
    texts.extend([
        "",
        "abc",
        "x.y",
        "é.A",
        "_eu.glow",
        "z.-bad",
        "z.7",
        "a.b-9",
        "1.5px",
        "a..b",
        ".ui",
        "a.",
        "x_y.a.b",
        "π💧 A+B,c",
        "a b c",
        "a\nb",
        "-_.",
        "0#1",
        "aé.b",
        "東京.漢字",
    ]);
    for text in texts {
        let words: Vec<_> = scan::words(text)
            .map(|w| [(w.as_ptr() as usize) - (text.as_ptr() as usize), w.len()])
            .collect();
        println!(
            "DESIGN {}",
            serde_json::json!(["words", text, words, scan::dotted_name(text)])
        );
    }
    let axes: Vec<(String, Vec<String>)> = vec![
        ("size".into(), vec!["sm".into(), "lg".into()]),
        ("tone".into(), vec!["day".into(), "night".into()]),
    ];
    for n in 0..=2 {
        for text in [
            "",
            ", ",
            "size:sm",
            "size=x:y",
            "bad",
            "tone=night",
            "size=sm",
            "size=lg, tone=day",
            "tone=night,size=sm,tone=night",
            "size=lg size=x",
            "size=sm,size=lg",
            "size=sm, ,",
            "=x",
            "size=",
            "size=sm=lg",
            "size=sm\ttone=day",
            "夜=明",
            "size=💧",
        ] {
            let answer = check_pins(text, &axes[..n]).err();
            println!(
                "DESIGN {}",
                serde_json::json!(["pins", text, &axes[..n], answer])
            );
        }
    }
}

#[test]
fn design_leaf_vectors() {
    let s = Span::default();
    let id = |k: &str| Expr::Ident(k.into(), s);
    let lit = |k: &str| Expr::Str(k.into(), s);
    let pair = |a, b| Expr::Ternary(Box::new(id("test")), Box::new(a), Box::new(b), s);
    let bind = |k: &str, v, b| Expr::Let {
        name: k.into(),
        value: Box::new(v),
        body: Box::new(b),
        span: s,
    };
    for v in [
        id("x"),
        lit("a"),
        pair(lit("a"), lit("b")),
        bind("x", lit("a"), pair(id("x"), id("x"))),
        bind(
            "x",
            lit("a"),
            bind("y", id("x"), bind("x", lit("b"), pair(id("y"), id("x")))),
        ),
        bind("x", id("x"), id("x")),
        bind("z", lit("a"), id("b")),
        bind("x", pair(lit("a"), lit("b")), pair(id("x"), id("x"))),
    ] {
        let (data, items) = design_packet::leaf_rows(&v);
        let mut result = vec![];
        leaves(&v, &mut vec![], &mut result);
        let chosen: Vec<_> = result
            .iter()
            .map(|e| items.iter().position(|p| std::ptr::eq(*p, *e)).unwrap())
            .collect();
        println!("DESIGN {}", serde_json::json!(["leaves", data, chosen]));
    }
}

#[test]
fn design_measures() {
    use forma::Kind::*;
    let mut cx = LowerCx::default();
    for kind in [
        Color, Length, BoxShadow, TextShadow, Duration, Easing, Type, Family, Number,
    ] {
        println!(
            "DESIGN {}",
            serde_json::json!(["kind", kind as u32, kind_code(kind)])
        );
        cx.measures
            .push((kind.name().into(), kind, vec![kind.name().into()]));
        let kinds: Vec<_> = cx.measures.iter().map(|(_, k, _)| *k as u8).collect();
        println!(
            "DESIGN {}",
            serde_json::json!(["number", kinds, number_tokens(&cx)])
        );
    }
    let keys: Vec<_> = cx.measures.iter().map(|(k, ..)| k).collect();
    for text in [
        "",
        "x",
        "length",
        " \nlength\t",
        "\u{3000}box-shadow\u{a0}",
        " number",
        "Number",
        "color",
    ] {
        let index = measure_written(&cx, text)
            .map(|(kind, _)| keys.iter().position(|&s| s == kind.name()).unwrap());
        println!(
            "DESIGN {}",
            serde_json::json!(["measure", keys, text, index])
        );
    }
    for value in [
        "#111111",
        "color(--p 1 0 0)",
        "CoLoR(--x)",
        "mix(color(--ink))",
        "color(-",
        "color(--",
        "color(1)",
    ] {
        let mut d = forma::parse("forma t\n\ntheme\n  ink = #111111\n").unwrap();
        d.tokens[0].value.value = value.into();
        stand_in_profiles(&mut d);
        println!(
            "DESIGN {}",
            serde_json::json!(["profile", [value], d.tokens[0].value.value == "transparent"])
        );
    }
}
