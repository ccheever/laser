pub(crate) fn record_styles() {
    let mut vectors = Vec::new();
    let mut count = 0;
    let mut record = |styles: &[TextStyle]| {
        let result = match wrap(styles, Direction::Ltr) {
            Ok(Wrap::Word) => 0,
            Ok(Wrap::Cluster) => 1,
            Ok(Wrap::Never) => 2,
            Err(Refusal(name)) => match name {
                "line-break" => 3,
                "word-break: keep-all" => 4,
                "text-wrap: balance" => 5,
                "white-space: break-spaces" => 6,
                "letter-spacing" => 7,
                "mixed wrapping in one paragraph" => 8,
                "unicode-bidi" => 9,
                "text-align: justify" => 10,
                _ => panic!("{name}"),
            },
        };
        let data: Vec<_> = styles.iter().flat_map(|s| style_row(s, false)).collect();
        assert_eq!(laser_ct::ffi::ct_wrap(&data).unwrap(), result);
        vectors.push(data.len() as u8);
        vectors.push(result as u8);
        vectors.extend(data.into_iter().map(|x| u8::try_from(x).unwrap()));
        count += 1;
    };
    let mut s = TextStyle::default();
    for lb in [
        LineBreak::Auto,
        LineBreak::Loose,
        LineBreak::Normal,
        LineBreak::Strict,
        LineBreak::Anywhere,
    ] {
        s.line_break = lb;
        for wb in [
            WordBreak::Normal,
            WordBreak::BreakAll,
            WordBreak::KeepAll,
            WordBreak::BreakWord,
        ] {
            s.word_break = wb;
            for tw in [TextWrap::Wrap, TextWrap::Nowrap, TextWrap::Balance] {
                s.text_wrap = tw;
                for ws in [
                    WhiteSpace::Normal,
                    WhiteSpace::Nowrap,
                    WhiteSpace::Pre,
                    WhiteSpace::PreWrap,
                    WhiteSpace::PreLine,
                    WhiteSpace::BreakSpaces,
                ] {
                    s.white_space = ws;
                    record(std::slice::from_ref(&s));
                }
            }
        }
    }
    for i in 0..10 {
        let mut s = TextStyle::default();
        match i {
            0 => s.letter_spacing = LayoutUnit::from_raw(1),
            1 => s.word_spacing = LayoutUnit::from_raw(1),
            2 => s.line_height = Some(LayoutUnit::ZERO),
            3 => s.white_space = WhiteSpace::PreLine,
            4 => s.unicode_bidi = UnicodeBidi::BidiOverride,
            5 => s.text_align = TextAlign::Justify,
            6 => s.word_break = WordBreak::BreakAll,
            7 => s.unicode_bidi = UnicodeBidi::Isolate,
            8 => s.unicode_bidi = UnicodeBidi::Plaintext,
            _ => {}
        }
        record(std::slice::from_ref(&s));
        record(&[TextStyle::default(), s]);
    }
    std::fs::write("styles.bin", vectors).unwrap();
    let mut units = Vec::new();
    for px in [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        1e12,
        -1e12,
        0.,
        0.0078125,
        -0.0078125,
        1.5,
        -1.5,
        120.003,
        0.001,
        -0.001,
    ] {
        for m in [
            Rounding::Trunc,
            Rounding::Floor,
            Rounding::Ceil,
            Rounding::NearestAway,
        ] {
            let raw = unit(px, m).raw();
            assert_eq!(laser_ct::ffi::ct_unit_px(px, m as u32).unwrap(), raw);
            units.extend(px.to_bits().to_le_bytes());
            units.push(m as u8);
            units.extend(raw.to_le_bytes());
        }
    }
    println!("styles {count} units {}", units.len() / 13);
    std::fs::write("units.bin", units).unwrap();
}
