fn font_case(s: &str) {
    let mut out = vec![];
    if let Some(f) = font::parse(s) {
        out.extend([f.style, f.caps]);
        out.extend(f.weight.to_le_bytes());
        out.extend(f.stretch.to_le_bytes());
        out.extend(f.size.to_le_bytes());
        out.extend((f.families.len() as u32).to_le_bytes());
        for name in &f.families {
            blob(&mut out, name.as_bytes())
        }
        blob(&mut out, f.serialize().as_bytes());
        blob(&mut out, f.family_list().as_bytes());
    }
    emit("font", s.as_bytes(), &out);
}
fn fonts() {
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
