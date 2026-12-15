pub fn lc_record() {
    legacy::lc_cases();
    use exact_layout::WhiteSpace::*;
    for m in [Normal, Nowrap, Pre, PreWrap, PreLine, BreakSpaces] {
        for text in [
            "",
            "X\r\n\t\n\r",
            "é\u{ad}\u{b}\u{c}\u{85}\u{2028}\u{2029}\u{200e}\u{200f}\u{61c}",
        ] {
            let v = legacy::candidates(text, 7, m)
                .into_iter()
                .flat_map(|(r, c)| [r.start, r.end, c as usize])
                .collect::<Vec<_>>();
            println!("{}", serde_json::json!(["candidates", text, m as usize, v]));
        }
    }
    for (s, g, p) in [
        ("é", 233, 0),
        ("é", 233, 1),
        ("!", 33, 1),
        ("a", 65, 0),
        ("\r", 10, 0),
        ("\u{ad}", 8208, 0),
        ("\t", 32, 0),
        ("\u{b}", 32, 0),
        ("\u{c}", 32, 0),
        ("", 0, 0),
    ] {
        let para = Paragraph {
            text: s.into(),
            ..Default::default()
        };
        println!(
            "{}",
            serde_json::json!(["holds", s, g, p, para.holds(0, &[(g, p)])])
        );
    }
}
