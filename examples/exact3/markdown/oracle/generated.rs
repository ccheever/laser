// Combine block continuations and delimiters instead of sampling characters alone.
fn compose(count: usize) {
    let mut seed = 20261215u32;
    let mut number = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 6) as usize
    };
    let heads = [
        "", ">", "> ", "  > ", "- ", "1. ", "> - ", "# ", "  ", "- [x] ", "[^1]: ",
    ];
    let joins = [
        "", "\n", "\r\n", "\n>", "\n> ", "\n  ", "\n\u{a0}", "\n\t", "\n> > ",
    ];
    let left = [
        "[a](",
        "[](",
        "![x](",
        "[)](",
        "[a](<>",
        "[x](u",
        "<http://x/",
        "\x60 ",
        "\x60\x60 ",
        "**",
        "a _",
        "http://youtu.be/a",
        "~~~",
        "\x60\x60\x60",
        "π ",
    ];
    let right = [
        ")",
        " )",
        "<)",
        ">)",
        "u )",
        "\"t\")",
        "(t))",
        "\x60\\)\x60",
        "\x60",
        " \x60\x60",
        "**",
        "[^a]",
        "<[^x]",
        "~ ",
        "\x60 \nbody\n~~~",
        ")",
        "](a)",
        "(foo)",
        "🐚",
        "\r",
    ];
    let commands = [
        "bold",
        "link",
        "italic",
        "toggleTask",
        "heading",
        "newline",
        "figure",
        "codeblock",
    ];
    for i in 0..count {
        let head = heads[number() % heads.len()];
        let join = joins[number() % joins.len()];
        let a = left[number() % left.len()];
        let b = right[number() % right.len()];
        let text = match i % 8 {
            0 => format!("{a}{b}"),
            1 => format!("{head}{a}{join}{b}"),
            2 => format!("{head}[a]({a}{join}{b})"),
            3 => format!("{head}\x60 {a}{join}{b} \x60"),
            4 => format!("{head}{a}{b}{join}{}", right[number() % right.len()]),
            5 => format!("{head}{a}{join}{b}\n{head}[^a]"),
            6 => format!("{head}**{a}{join}{b}**"),
            _ => format!("{head}{a}{join}{b} {a}"),
        };
        let n = text.encode_utf16().count() + 1;
        let (x, y) = (number() % n, number() % n);
        let sel = Range::new(
            u32::try_from(x.min(y)).unwrap(),
            u32::try_from(x.max(y)).unwrap(),
        );
        style(&text, None);
        match number() % 5 {
            0 => {
                style(&text, Some(sel));
            }
            1 => {
                segments_with_fences(&text, 5);
            }
            2 => {
                pieces(&text);
            }
            3 => {
                selection(&text, sel);
            }
            _ => {
                plain(&text);
            }
        }
        wire::edit(&text, sel, commands[number() % commands.len()], "2");
        if i % 32 == 0 {
            let code = number() % 4096;
            let sign = ["+", "-", "0", "d"][number() % 4];
            let cfg = format!(
                r#"[{{"source":"a","name":"b","prefix":"\u{sign}{code:03x}","label":"\u{sign}{code:03x}"}}]"#
            );
            parse(&cfg, &cfg);
            CFG.with(|v| v.borrow_mut().clear());
        }
    }
}
#[test]
fn generated() {
    compose(65536);
}
