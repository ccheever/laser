// Exercise individual delimiters around the thresholds used by the scanner.
fn boundaries() {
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
