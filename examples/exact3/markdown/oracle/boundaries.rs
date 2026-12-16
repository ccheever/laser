// Exercise individual delimiters around the thresholds used by the scanner.
fn boundaries() {
    for s in ["###### six","####### seven","######","#######","######\tseven","> ####### quoted"] {
        style(s,None);
        plain(s);
    }
    for s in [
        "alpha\n---|---\nb|c",
        "alpha|beta\n---|---\nb|c",
    ] {
        style(s, None);
    }
    for s in [
        "x[]()",
        "a[](x)",
        "**b**![]()",
        "**b**[^q]",
        " [^n]",
        "[^n]: **xx**",
        "> **q**",
        "## **b**",
        "9. **a**",
    ] {
        reply_runs(s);
    }
    for s in [
        "~~~\n\n~~~",
        "~~~\n\n",
        "[a]() [b]()",
        "[a](u) [b](v)",
        "[a](u) [b](u)",
        "[a](u)[b](v)",
        "**a** [x](u)",
    ] {
        selection(s, Range::new(0, u32::MAX));
        selection(s, Range::new(3, 5));
        selection(s, Range::caret(6));
    }
    let mut v = Styled::default();
    v.hidden.extend([Range::new(0, 1), Range::new(2, 3)]);
    log_case(
        18,
        "",
        Range::default(),
        "0:0:2:0:1:2:3:0:",
        &Atoms::default(),
        &stock::wire::styled(&v),
    );
    for tail in [
        r#",{"\q":"x"}]"#,
        r#",{"\u000x":false}]"#,
        r#",{"a":"\q"}]"#,
        r#",{"x":"a"#,
        r#",{"x":"a"}"#,
        r#",{"x":"#,
        r#",{"x""#,
        r#",{"x": "#,
    ] {
        let cfg = format!(r#"[{{"source":"a","name":"n","prefix":"x"}}{tail}"#);
        parse(&cfg, &cfg);
    }
    for s in [
        "[x](1:x)",
        "[x](.a:z)",
        "[x](-z:)",
        "[x](A:x)",
        "[x](a:/x)",
        "[x](a:\\x)",
        "[x](a+b:c)",
        "[x]()",
    ] {
        let mut key = String::new();
        stock::wire::json_string(&mut key, s);
        let kinds = parse(
            r#"[{"name":"rel","link":"relative"}]"#,
            &format!(r#"[{{"source":{key},"label":"found"}}]"#),
        );
        style_with(&format!("{s} "), None, &kinds);
    }
    for (s, n, c) in [
        ("****", 2, "bold"),
        ("**", 1, "italic"),
        ("~~~~", 2, "strike"),
        ("\x60\x60", 1, "code"),
        ("**a**", 0, "bold"),
    ] {
        wire::edit(s, Range::caret(n), c, "");
    }
    for s in [
        "[^18446744073709551614]",
        "[^18446744073709551615] [^1]",
        "[^18446744073709551616]",
        "[^18446744073709551620]",
        "[^0][^2][^1][^18446744073709551615]",
    ] {
        wire::edit(s, Range::caret(0), "footnote", "");
    }
    for s in [
        "https://x.com/a/invalid/12",
        "https://youtube.com/watch/extra?v=id",
        "https://youtube.com/nope?v=id",
        "https://youtube.com/?v=x",
    ] {
        embed(s);
    }
    for s in [
        "[a](a b\n)",
        "[a](a b\n )",
        "[a](a b\nc)",
        "[a](u\n'v')",
        "[a](a b\n> )",
    ] {
        style(s, None);
    }
    for s in ["a|b\n| : |", "a|b\n-:-", "a|b\n|-:|"] {
        style(s, None);
    }
    let mention = parse(
        r#"[{"name":"mention","prefix":"@"}]"#,
        r#"[{"source":"@q","label":"mention"}]"#,
    );
    for i in [1, 2, 3] {
        plain_range("@q a", Range::new(i, 4), &mention);
    }
    for tail in ["x", "# x", "\na|b\n-|-", "\n- y"] {
        pieces(&format!("a|b\n-|-\n{tail}"));
    }

    for s in ["- **ab**", "- **aé**"] {
        edit(s, Range::new(3, 4), Command::Newline);
        edit(s, Range::new(6, 7), Command::Newline);
    }
    let codes: String = (0u8..=127).map(char::from).collect();
    let mut out = String::new();
    stock::wire::json_string(&mut out, &codes);
    log_case(11, &codes, Range::default(), "", &Atoms::default(), &out);

    for s in [
        "https://youtube.com/watch?v=a_b-2&start=00s#x",
        "HTTP://M.YOUTU.BE/q?t=1ss",
        "https://youtube.com/watch?z=&v=&v=id",
        "https://youtube.com/watch/?v=z#t=80",
        "https://youtube.com/live/1?a=b&t=3s&end=4",
        "https://youtube-nocookie.com/embed/A",
        "https://youtube.com/shorts/",
        "https://youtube.com/watch",
        "https://youtu.be/",
        "https://youtu.be/id?start=&t=9",
        "https://youtu.be/id?t=3x",
        "https://youtu.be/id?t=3",
        "https://mobile.twitter.com/a/status/1",
        "https://x.com/b/status/",
        "https://x.com/b/status/1a",
        "https://www.instagram.com/tv/a",
        "https://instagram.com/p/ab!c",
        "https://instagram.com/x/a",
        "https://m.tiktok.com/@x/video/123/",
        "https://tiktok.com/x/video/123",
        "https://tiktok.com/@x/audio/12",
        "https://vm.tiktok.com/ab_",
        "https://vt.tiktok.com/-",
        "https://youtu.be/,",
        "https://youtu.be/?x",
    ] {
        embed(s);
        segments(&format!("![alt]({s})"), 0);
    }
    for ext in [
        "mp4", "Mp4", "MP4", "M4V", "m4v", "MOV", "WeBm", ".mov", "m4v#", "m4v?", "mp", "web",
        "movx", "mp4/q",
    ] {
        video(ext);
        video(&format!("a.b.{ext}"));
        segments(&format!("![a](v.{ext})"), 0);
    }
    for s in [
        "a\nb",
        "a\n\nb",
        "🐚\nx",
        "x\n~~~,",
        "~~~WiDget c\nx\n~~~",
        "~~~x3wd\nx",
        "~~~exact-widget",
        "~~~exact-chart",
        "~~~exact-math",
        "~~~exact-diagram",
        "~~~js\n~~~\n",
        " | a | b |\n|:---:|---:|\n|d|é|",
        "a | b\n---|---\n||",
        "\t| |",
    ] {
        for n in [1, s.len() - 1, s.len(), u32::MAX as usize] {
            segments_with_fences(s, n);
        }
        pieces(s);
    }
    for s in [
        "- **ab**",
        "> **a *bc* d**",
        "- <http://a.b/c_d>",
        "- [ab](url)",
        "- \x60 a \x60",
        "- \x60\x60a\x60b\x60\x60",
        "9. a\n10. b\n  2. c\n9. d",
        "1. a\n   b\n2. c",
        "  1. z\n2. x",
        "- [X] hi",
        "> - [ ] ",
        "  > 3) hi",
        "1. \n2. b",
        "# *aé*",
        "~~~\n  a\n~~~",
    ] {
        let n = u32::try_from(s.encode_utf16().count()).unwrap();
        for i in 0..=n.min(19) {
            wire::edit(s, Range::caret(i), "newline", "");
            if i % 3 == 0 && i < n {
                wire::edit(s, Range::new(i, i + 1), "newline", "");
                selection(s, Range::new(i, i + 1));
            }
        }
    }
    let cfg = parse(
        r#"[{"name":"a","link":"relative"},{"name":"b","prefix":"@π"},{"name":"c","link":"z:"}]"#,
        r#"[{"source":"[x](a)","label":"A"},{"source":"[x](Z:)","label":"Z"},{"source":"[x](//h)"},{"source":"[x](c:/x)"},{"source":"@a","ariaLabel":"b"}]"#,
    );
    for s in [
        "[x](a) ",
        "[x](a)",
        "[x](//h) ",
        "[x](c:/x) ",
        "[x](Z:)",
        "[x](z:ab)",
        "[x](z)",
        "@a ",
        "x@a ",
        "πx ",
        "@\"a\\\"b\" ",
        "@\"a\\zb\" ",
        "@\"a\\\\b\" ",
        "@\"a\nb\" ",
        "@\"abc",
        "@\"\" ",
        "ππ ",
        "π ",
        " @a@b ",
        " **@a** ",
    ] {
        style_with(s, None, &cfg);
        pieces_with(s, &cfg);
        wire::selection_with(
            s,
            Range::new(
                0,
                u32::try_from(s.trim_end().encode_utf16().count()).unwrap(),
            ),
            &cfg,
        );
    }
    for c in [
        '\x0b', '\x0c', '\u{85}', '\u{a0}', '\u{1680}', '\u{180e}', '\u{2000}', '\u{200a}',
        '\u{200b}', '\u{2028}', '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{fffe}',
    ] {
        let s = format!("{c}@a{c}**b**{c}πz{c}");
        style_with(&s, None, &cfg);
        wire::edit(&s, Range::new(0, u32::MAX), "italic", "");
    }
}
