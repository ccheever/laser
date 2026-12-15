fn audit_cases() {
    for s in [
        "\x60\x60 \n \x60\x60",
        "> \x60 a\n> \x60",
        "http://youtu.be/a)",
        "http://youtu.be/a(",
        "http://youtu.be/s<[^a]",
        "http://YOUTUBE.com/shorts/v>)[^b]",
        "\x60\x60\x60\r",
        "~~~\r",
        ">[](a\n>)",
        "> [t](u\n> \"title\")",
        ">[](\n><)",
        ">[)](\n>b )",
        "- [t](u\n  \"title\")",
        "[](\x60\\)\x60",
        "[a](<>\n\u{a0})",
        "[&](\n\u{a0}<)",
        "\x60\x60\x60~ ",
        "~~~\x60 \nbody\n~~~",
    ] {
        style(s, None);
        plain(s);
        segments_with_fences(s, 0);
        segments(s, 0);
        pieces(s);
        selection(s, Range::caret(1));
    }
    for n in [0, 1, 6, 7, 255] {
        edit(
            if n < 2 { "#" } else { "######" },
            Range::caret(0),
            Command::Heading(n),
        );
    }
    wire::edit("\x60\x60\x60", Range::new(2, 3), "bold", "");
    parse("", r#"[{"source":"a","label":"\u+041"}]"#);
    parse(r#"[{"name":"\u+041","prefix":"\u+042"}]"#, "");
    for n in [254, 255, 256] {
        style(&format!("{} a", ">".repeat(n)), None);
    }
    for n in [508, 510, 512] {
        style(&format!("{}- a", " ".repeat(n)), None);
    }
    for s in [
        "123456789. b",
        "1234567890. b",
        "[a](b (t))",
        "[a](b ((t)))",
        "   > a",
        "    > a",
        "- [ ] e",
        "- [ ]e",
        "- [ ]",
        "   ~~~",
        "    ~~~",
    ] {
        style(s, None);
    }
    for n in [31, 32, 33] {
        let mut s = "**a** . ".repeat(n / 2);
        if n % 2 == 1 {
            s.push_str("**a**");
        }
        assert_eq!(
            stock::reply_runs(&s).unwrap().len(),
            if n > 32 { 1 } else { n }
        );
        reply_runs(&s);
    }
}

fn second_audit() {
    let kinds = r#"[{"name":"m","prefix":"@"}]"#;
    for c in ["", " ", "\t", "\r", "\n", "\r\n", "\u{000b}"] {
        let source = format!("@\"a{c}b\"");
        let mut key = String::new();
        stock::wire::json_string(&mut key, &source);
        let faces = format!(r#"[{{"source":{key},"label":"HIT"}}]"#);
        let atoms = parse(kinds, &faces);
        style_with(&format!("{source} "), None, &atoms);
    }
    let atoms = parse(kinds, r#"[{"source":"@\"a\rb\"","label":"HIT"}]"#);
    style_with("@\"a\rb\" ", None, &atoms);
    for t in [
        "42", "42s", "42ss", "42sss", "42ss&x=1", "42sS", "ss", "42.1ss",
    ] {
        let s = format!("https://www.youtube.com/watch?v=abcdefghijk&t={t}");
        embed(&s);
        segments(&s, 0);
    }
    for cell in [r"right\|", r"right|", r"\|", "|", r"right\\|"] {
        let s = format!("a|b\n-|-\nx|{cell}");
        segments(&s, 0);
        segments_with_fences(&s, 1);
    }
    for s in [
        "![x]za)",
        "![x](a)",
        "![x])",
        "![x] (a)",
        "[x]zhttps://youtu.be/a)",
    ] {
        segments(s, 0);
        style(s, None);
    }
    for n in 1..=6 {
        pieces(&format!("{} text \x60code\x60", "#".repeat(n)));
    }
    for k in [
        r#"[{"name":"\uD800\uDC00","prefix":"@"}]"#,
        r#"[{"name":"\uD800xuDC00","prefix":"@"}]"#,
        r#"[{"name":"\uD800\xDC00","prefix":"@"}]"#,
        r#"[{"name":"\uD800\uDC0","prefix":"@"}]"#,
    ] {
        parse(k, "");
    }
    let empty = parse("", "");
    for i in 0..=3 {
        plain_range("- ab", Range::new(i, 4), &empty);
        plain_range("- [ ] ab", Range::new(i + 3, 8), &empty);
    }
    for middle in ["1. b", "  1. b", "    1. b", "", "  ", "   "] {
        let s = format!("  1. a\n{middle}\n  2. c");
        edit(&s, Range::caret(6), Command::Newline);
    }
}
