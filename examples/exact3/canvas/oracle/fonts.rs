fn font_case(s: &str) {
    let mut out = vec![];
    if let Some(f) = font::parse(s) {
        out.extend([f.style, f.caps]);
        out.extend(f.weight.to_le_bytes());
        out.extend(f.stretch.to_le_bytes());
        out.extend(f.size.to_le_bytes());
        out.extend((u32::try_from(f.families.len()).expect("length exceeds u32")).to_le_bytes());
        for name in &f.families {
            blob(&mut out, name.as_bytes())
        }
        blob(&mut out, f.serialize().as_bytes());
        blob(&mut out, f.family_list().as_bytes());
    }
    emit("font", s.as_bytes(), &out);
}
fn fonts() {
    use exact_canvas::TextEngine;
    for size in [0., 0.5, 20., 35.25] {
        let font = font::Font { size, ..Default::default() };
        for text in ["", "a b", "☃"] {
            let raw = font::Estimate.measure(&font::TextRun {
                text, font: &font, rtl: false, kerning: 0, letter_spacing: 1., word_spacing: 2.
            });
            let mut input = doubles(&[size]);
            input.extend(text.as_bytes());
            emit("estimate_raw", &input, &doubles(&raw.to_array()));
        }
    }
    for size in [-10.0, f64::NAN, f64::NEG_INFINITY, -0.0, f64::INFINITY, -f64::MAX, -f64::from_bits(1)] {
        let f = font::Font { size, ..Default::default() };
        let mut data = vec![f.style, f.caps];
        data.extend(f.weight.to_le_bytes());
        data.extend(f.stretch.to_le_bytes());
        data.extend(size.to_le_bytes());
        data.extend(u32::try_from(f.families.len()).unwrap().to_le_bytes());
        for name in &f.families {
            blob(&mut data, name.as_bytes());
        }
        emit("public_font", &data, f.serialize().as_bytes());
    }
    for s in include!(env!("FONTS")) {
        font_case(s)
    }
    for s in include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/cases.txt")).lines() {
        if let Some(text) = s
            .strip_prefix("font = \"")
            .and_then(|s| s.strip_suffix('"'))
        {
            font_case(text)
        }
    }
    for s in [
        "",
        "1px x,",
        "1px 'x' y",
        "1px ,",
        "1px / 1rem",
        "12px / 0 a",
        "12px / -2px a",
        "0px ''",
        "-0px x",
        "-1rem x",
        "lighter 12px inherit",
        "1px 123",
        "1px '123'",
        "1px A B, 'c,d', Î",
        "0.999 10px a", "1 10px a", "1.001 10px a", "1000 10px a", "1001 10px a",
        "1000.5 1px X",
        "1000 1px X",
        "2e2 1px x",
        "italic italic 1px X",
        "1px\u{2000}SYSTEM-UI",
        "12px 'X",
        "12px '\"a\"'",
        "oblique 0.3turn large mono",
        "smaller X",
        "normal normal normal normal normal 10px X",
        "1px /bad X",
        "oblique 1rad 8px A",
        "1px 中 文",
        "12px 'A B' C",
    ] {
        font_case(s)
    }
    for (i, unit) in [
        "px", "pt", "pc", "in", "cm", "mm", "q", "rem", "em", "ex", "ch", "%",
    ]
    .iter()
    .enumerate()
    {
        for n in [-1., 0., 0.25, 1., 111.5] {
            font_case(&format!(
                "{} {} {}{unit} {} , 'x y'",
                font::STRETCH[i % 9].0,
                100. + n,
                n,
                font::GENERIC[i]
            ));
        }
    }
}

fn text_settings() {
    let stretch = font::STRETCH.map(|(k, _)| k);
    let groups: [&[&str]; 7] = [
        &font::ALIGN,
        &font::BASELINE,
        &font::DIRECTION,
        &font::KERNING,
        &font::RENDERING,
        &font::CAPS,
        &stretch,
    ];
    for (tag, names) in groups.into_iter().enumerate() {
        for s in names
            .iter()
            .copied()
            .chain(["", "START", "Bad", "normal ", "none", "Auto"])
        {
            let ctx = Context2d::new();
            let result = match tag {
                0 => {
                    ctx.set_text_align(s);
                    ctx.text_align()
                }
                1 => {
                    ctx.set_text_baseline(s);
                    ctx.text_baseline()
                }
                2 => {
                    ctx.set_direction(s);
                    ctx.direction()
                }
                3 => {
                    ctx.set_font_kerning(s);
                    ctx.font_kerning()
                }
                4 => {
                    ctx.set_text_rendering(s);
                    ctx.text_rendering()
                }
                5 => {
                    ctx.set_font_variant_caps(s);
                    ctx.font_variant_caps()
                }
                _ => {
                    ctx.set_font_stretch(s);
                    ctx.font_stretch()
                }
            };
            let mut input = vec![tag as u8];
            input.extend(s.as_bytes());
            emit("attribute", &input, result.as_bytes());
        }
    }
    for s in [
        "",
        "0",
        "0px",
        "1e2px",
        &format!("1e{}px", "0".repeat(60)),
        &format!("1e{}px", "0".repeat(61)),
        &format!("1e{}px", "0".repeat(65)),
        &format!("{}1em", "0".repeat(509)),
        "2%",
        "+1.5PX",
        " -3.5EM ",
        "0.001rem",
        ".5ex",
        "2Ch",
        "\u{2005}2.75pt\u{3000}",
        "-0q",
        "0.1pc",
        "-21cm",
        "22mm",
        "1in",
        "NaNpx",
        "bad",
        "1em xyz",
        "1 px",
        "1e",
        "px",
        ".q",
        "1px/",
    ] {
        let ctx = Context2d::new();
        ctx.set_letter_spacing("3px");
        ctx.set_letter_spacing(s);
        ctx.set_word_spacing("3px");
        ctx.set_word_spacing(s);
        let mut out = vec![];
        blob(&mut out, ctx.letter_spacing().as_bytes());
        blob(&mut out, ctx.word_spacing().as_bytes());
        for size in [10, 20] {
            ctx.set_font(&format!("{size}px sans-serif"));
            ctx.fill_text("a b", 1., 2.).unwrap();
            ctx.stroke_text("x", 1., 2.).unwrap();
            out.extend(operands(&ctx, Op::Font, 0, 32));
        }
        emit("spacing", s.as_bytes(), &out);
    }
    for n in 0..=13 {
        let mut v = (0..n).map(|i| i as f64 + 0.5).collect::<Vec<_>>();
        if n > 1 {
            v[n - 2] = f64::INFINITY;
        }
        if n > 2 {
            v[n - 3] = f64::NAN;
        }
        emit(
            "raw",
            &doubles(&v),
            &doubles(&font::RawMetrics::from_slice(&v).to_array()),
        );
    }
}
